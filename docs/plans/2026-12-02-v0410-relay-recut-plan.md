# v0.4.10: the relay (the plan, re-cut)

**Date:** 2026-12-02, finished 2026-12-03. **Status:** rounds 1 and 2 applied (the review
`docs/reports/2026-12-02-v0410-relay-recut-review.md` and the re-review `…-rereview.md`, both FAIL; the last two sections
say what each changed). Round 2 was the last review (`CLAUDE.md`, "Workflow"); what is still open is in §17, for
Quinn. Written by `planner` on
`docs/v0410-relay-recut` (cut from `origin/main`).

**Size: Contract.** The relay handles a student's site logins, keeps sign-in cookies on the computer, adds a database
table and changes what one contract-list test pins (`engine/tests/site_table.rs`, on the list once v0.4.4 lands). The
roadmap sizes it the same way (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1521`). So this plan follows the Contract
rules: a fidelity ledger (§10), review checkpoints (§14), `contract-reviewer` on every diff marked **CR**, and a live run
before the PR is called ready (§11).

**What it carries out.** The signed design, `docs/specs/2026-09-17-c5-relay-fetch-design.md` ("the design"): decisions
C5-D1 to C5-D8 (`:47-56`) and the five controller rulings R-C5-plan-1 to 5 (`:11-15`). The design stands. Its plan,
`docs/plans/2026-09-17-c5-relay-fetch-plan.md` ("the old plan": twelve tasks, no code built), was written thirty-six
amendments ago. The roadmap asks for this re-cut before any code (`roadmap:1511-1519`). **This plan replaces the old
plan's task list.** The old plan stays in the repository as the record of three fix rounds; a builder reads a part of it
only where a task here names that part.

**Where code is cited.** Every `path:line` was read in this worktree, cut from `origin/main` at `98d918b9`, unless
marked otherwise. `origin/main` has since moved one merge, to `cbe4b683` (PR #132, the guard). Round 1's fact check
found that its diff touches only `billing-checkout`, `stripe-webhook`, `cloud/supabase/README.md` and reports, so no
line cited here moved; that was not re-checked by the author (no shell in round 1). v0.4.4's code is not on `main`. Where this plan needs it, it cites the spec
(`docs/specs/2026-12-01-sources-in-the-console-design.md`, "the sources spec"), the plan
(`docs/plans/2026-12-02-v044-sources-in-the-console-plan.md`, "the v0.4.4 plan"), or the lane's files as built so far,
read only and cited as **"the v0.4.4 lane, unmerged"**. The old plan runs past 4,860 lines. It was read in these ranges: `:1-487`,
`:959-992`, `:1101-1124`, `:3894-4003`, `:4302-4500`, `:4629-4842`, and its heading map. Its other ranges were not read,
and §16 says what that leaves open. Anything not confirmed is marked `unverified` and listed in §16 with the check that
settles it.

**Quinn's steers of 2026-12-02,** verbatim (`HANDOFF.md:25-27`, `:41`):
- "It should be noted; nothing we do waits on accounts. There are no users UNTIL the pilot, so our focus should be
  implementing fast."
- "In fact, going forward, can we just forget about terms of service, privacy policy, and specific wording? I just want
  to make the product how I want and make it well. Then, before the pilot, we can work out what needs to be updated."
- "Merge as it passes, tag later (Recommended)"
- On amendment Drafts A and C: "Build on my rulings, sign later (Recommended)"

How this plan applies them: no task waits for an account count or for the wording of signed or published text. No task
edits `site/terms.html`, `site/privacy.html` or `PRIVACY_VERSION`. §15 lists every published sentence this release
makes stale, with the design's drafts. Finished work merges on green CI and a passing review. Tags, production, money
and `CLAUDE.md` rule changes wait for Quinn's word (§14).

**Who runs what.** The dispatch's map:

| Agent | Model and effort |
|---|---|
| `implementer` | Opus 5.5, medium. **High** on every task marked **CR**: a silent error there could send a login to the wrong place |
| `test-writer`, `reviewer`, `cloud-engineer`, `integrator` | Opus 5.5, high |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh |
| `docs-keeper` | Sonnet 5.5, high |
| `explorer`, `mechanical` | Sonnet 5.5, medium |
| `planner`, `debugger` | Opus 5.5, xhigh |

- **Nothing delegated runs on Fable.** The main session is the only Fable agent, and Fable for any delegated agent is
  Quinn's call (`CLAUDE.md:122-124`, `:155`). The rows above are the dispatch's map and match `CLAUDE.md:130-136`.
  Whether Quinn wants any delegated role on Fable is question 11 (§17). If Quinn's own words on it exist, they are
  recorded with their date and source in `HANDOFF.md` before any dispatch uses them; until then, the map holds.
- Every dispatch passes the model and the effort by hand.
- Every task that changes code ends with `reviewer` on its diff. A task marked **CR** also goes to `contract-reviewer`.
  Each review report lands in `docs/reports/`.
- TDD: each task writes its test first and sees it fail. A task that only pins behaviour that already holds says so in
  its commit.
- Two failed attempts move a task one level up, effort before model (`CLAUDE.md`).
- Staging deploys and every live read are the main session's. No subagent holds a session or a login.

---

## 0. In one page

**What the student gets.** Nothing they can see on a good day: the same list from the same two sites. What changes is
who knows how to read a site. Today the app does: the steps, the addresses and the page reading are compiled into it, so
a site that changes its page breaks every student until a new app ships. After this release our cloud holds the steps.
It tells the app which page to ask for; the app asks, from the student's own computer, fills the login in at the last
moment, and sends back what the site answered. A broken site is then fixed by a cloud deploy, with no app update
(`roadmap:1502-1509`, `:1524-1526`).

**What never changes.** The login never leaves the computer (`VISION.md:184-187`). The app keeps one small table of
which addresses each login may be sent to, and refuses every other address, ours included (design `:262-268`).

**What the reading found.** Five things matter most; §2 has all twenty-two.
1. v0.4.4 already builds most of what the relay needs on the computer: the table of sites and their addresses, the
   rule for one address, the credential store interface, the "Sign in again" action in Settings, and the heads-up that
   says a login stopped working. The old plan built its own copy of each. This plan builds none of them (§3).
2. Since the design was signed the app learned to read **how much of each assignment is done** from the sites' pages,
   on the computer. That reading lives in the two files this release deletes. So it moves to the cloud with the rest,
   and the cloud's answer gains one list (P10). If v0.4.7 is on `main`, the same goes for each task's link (P11, and
   question 9, because v0.4.7's note decided the opposite).
3. The design's tests reach a pretend site on `127.0.0.1`. The address rule, as v0.4.4 built it, refuses that address
   on purpose. The old plan loosened the rule under test. This plan does not (P5).
4. "Sign in again" checks a new login by running discovery, and the wizard runs discovery before a vault exists. Both
   become relayed jobs, so both need a signed-in account at that moment. Whether the wizard has one is `unverified` and
   is the first thing T0 reads (§16, U1).
5. Nothing settles what seals the kept sign-ins on a Mac. Signed text settles only where app data lives there. Until
   v0.4.23 a Mac build keeps nothing on disk, and it cannot sign in to a site anyway, because it has no credential
   store yet (§4).

**What is built.** Twenty dispatched tasks and three steps of the main session's (T0, S1, S2), in waves 0 to 6 (§7,
§8): the relay module in the engine (seven small files), one cloud function
with a table and two site plans, the wiring into `coursework` and `coursework-discover`, the pause, and the deletion of
the two device readers with every test they carried given a named successor (§9).

**What is not built here.** The privacy page's new words, the terms sentence and the version bump: all three are
drafted in §15 and wait for the one pass before the pilot. Production: every production step is Quinn's (§14).

**What waits for Quinn.** Fourteen questions, each with a recommendation (§17). None of them stops wave 1. Three hold
something later: question 9 (how much is done, and links, from the cloud) holds wave 3; question 12 (a saved login
discards the kept sign-in) holds one call in wave 4; question 6 (Draft E) holds the deletion's merge. Question 14 (one
more wrong VHL password) holds one task of wave 2, T8b, and only if v0.4.4's VHL check was run without the fact T8b
needs. The rest, question 2 (pause or retry) among them, are built to their recommendations. Production and the tag wait for Quinn's word (§14).

---

## 1. The pre-flight, run again

The old pre-flight was taken at `86a1482`, and `HANDOFF.md:589` asks for it to be re-run first. Where its own record
lives was not found here (`unverified`). Its shape is the one the C3 ledger shows (`docs/reports/2026-09-25-c3-account-vault-sdd-ledger.md:546-570`): every symbol a task
consumes is opened and checked. This is that scan against today's worktree. **Holds** means the thing is there and does
what the design needs. **Moved** means it holds at a new line. **Gone** and **Changed** each point at the decision in
§2 that answers them.

### 1.1 The engine

| # | The design or old plan relies on | Cited there | Today | Result |
|---|---|---|---|---|
| F1 | The slot is `coursework → ingest → judge → rank` | design `:64` (`scheduler.rs:339`) | `slot_argv`, `app/src/scheduler.rs:520-553`: `sync`, `coursework`, `grades` when a bundle exists, `ingest` when `ingest_included(vault)` (`:538`), `judge` only for `JudgePlan::Cloud` (`:541-550`), `rank` | Changed; the run still lives inside one slot. P1 |
| F2 | `coursework` resolves a `CloudClient` and takes the cloud path | design `:65-67` (`coursework.rs:1540`) | `cloudmodel::resolve`, `engine/src/cloudmodel.rs:164`; the choice is at `engine/src/coursework.rs:1923-1937` | Moved. After v0.4.4 it is `resolve_with(vault, store)` (v0.4.4 plan `:467-471`). P6 |
| F3 | `post_coursework`'s reply decoder is kept | design `:80` (`:670`) | `post_coursework`, `coursework.rs:976-1022`; `assignment_from_row`, `:888`; `PostCourseworkResult`, `:968` | Moved. P13 |
| F4 | `discover_json` prints `{zybooks, vhl, errors}` | design `:82` (`:1290`) | `coursework.rs:1602-1674`, Windows only; its off-Windows twin at `:1678-1689` | Moved. v0.4.4 removes the split (v0.4.4 plan `:463-466`). P14 |
| F5 | `redact` keeps `credential_target` off the wire | design `:87` (`:565`) | `redact`, `coursework.rs:846`; the two allow lists, `:842-843` | Moved, holds. After v0.4.4 it reads the site row's `redact_allow` (v0.4.4 plan `:404`) |
| F6 | `fetch_zybooks`, `fetch_vhl`, `collect`, `Fetcher`, `route_zybook`, `BookRouting`, `zybooks_rows`, `vhl_rows` are what leaves | design `:516-518` (`:464`, `:511`) | `Fetcher` `:664`; `BookRouting` `:681`; `route_zybook` `:692`; `fetch_zybooks` `:701`; `fetch_zybooks_into` `:711-750`; `fetch_vhl` `:777`; `fetch_vhl_into` `:786-805`; off-Windows stubs `:810-832`; `zybooks_rows` `:1544`; `vhl_rows` `:1572`; `collect` `:1696-1753` | Moved. All still there. §9 |
| F7 | `scrub`, `quote`, `json_escape_ascii` move to the relay with their tests | design `:523-525` (`zybooks.rs:434`, `:454`, `:471`) | `engine/src/zybooks.rs:521`, `:541`, `:558`. Two callers outside the reader, not one: `cloudmodel.rs:304` and `engine/src/calfeed.rs:993` both call `crate::zybooks::scrub` | Moved, holds. T1 moves both call sites |
| F8 | zyBooks' flow, step for step | design `:442-452` | `SIGNIN_URL` `zybooks.rs:34`; `BASE` `:35`; `USER_AGENT` `:42`; `require_success` `:408`; `zybooks_headers` `:612`; `get_json` `:643`; `signin` `:661`; `fetch_zybook_codes` `:690`; `fetch_assignments` `:716`; `fetch_payloads` `:737-738` | Moved, holds |
| F9 | VHL's flow, step for step | design `:454-464` | `engine/src/vhl.rs`: `default_opener` `:391`; `parse_user_session_form` `:444`; `first_dashboard_link` `:508`; `quote_plus` `:558`; `urlencode` `:574`; `login_and_fetch_dashboard` `:589` | Moved, holds |
| F10 | The stays list: `Assignment`, `SourceError`, `sync_coursework`, `load_coursework_config`, `resolve_timezone`, the map cards, `FAILURE_MARKERS`, `rank_warnings` | design `:528-530` | `coursework.rs:31`, `:63`, `:321`, `:134`, `:157`; `propose_map_cards` `:1127`; `asked_map_keys` `:1265`; `FAILURE_MARKERS` `:1758-1770` (seven); `rank_warnings` `:1798` | Moved, holds |
| F11 | The same stays list keeps `coursework_request` and `post_coursework` | design `:529-530` | Both exist (`:945`, `:976`). After the relay nothing calls either | Changed. The old plan already caught it (old plan `:4371-4378`). P13 |
| F12 | The device does no page reading after C2 | design `:519` ("The parsers left in C2") | It does. `zybooks::completions` (`zybooks.rs:340`) and `vhl::completions` (`vhl.rs:305`) read the raw pages on the device on both paths: the account path (`coursework.rs:925-940`, `:1111`) and the local path (`absorb_zybooks_book`, `:773`; `fetch_vhl_into`, `:803`). Both fill the sink the run acts on (`:1943-1962`) | **Changed.** Added 2026-10-23, after the design. P10 |
| F13 | `parse_duration_hours` follows the VHL parser to the cloud | design `:525-526` | `coursework.rs:103`; the cloud has its own, `parse_vhl.ts:44` | Holds. Deleted in T12 |
| F14 | The password is read with `wincred::read_credential` | design `:130` (`wincred.rs:145`) | Still the read today (`coursework.rs:718`). v0.4.4 moves every read behind `credstore::CredStore` (v0.4.4 plan `:463`) | Changed. P6 |
| F15 | The login card goes through `info::open_info` | design `:320-324` | `engine/src/info.rs:69`, `:108`, `:157` exist. v0.4.4 files the same fact a different way | Changed. P8 |
| F16 | `coursework` is gated past the 72-hour grace; `coursework-discover` is not | design `:547-552` | `entitle::gate`, `engine/src/main.rs:447`; the gated five are pinned at `engine/tests/entitlement_gate.rs:239`, `:323` | Holds |
| F17 | The child timeout is 20 minutes | design `:194` (`scheduler.rs:27`) | `CHILD_TIMEOUT`, `app/src/scheduler.rs:28` | Moved, holds |
| F18 | `ring` and `base64` have left `engine/Cargo.toml` | old plan `:100-278`, as read | `ring = "0.17"` is there (`engine/Cargo.toml:42`). `base64` is gone (`:41`) and refused by test (`engine/tests/dependency_boundary.rs:74-77`) | Half wrong. Nothing the relay needs changes: the hand-written base64 encoder stands |
| F19 | The `cookies` comment to rewrite | design `:540` (`Cargo.toml:38-42`) | `engine/Cargo.toml:47-51` | Moved. T12 |
| F20 | DPAPI through the `windows` crate | design `:290-292` | The crate is there with two features, `Win32_Security_Credentials` and `Win32_Foundation` (`engine/Cargo.toml:56-57`). Neither is the one DPAPI needs | Changed: T3 adds one feature. Its name is `unverified` (U6) |
| F21 | A mail tripwire reads the two reader files as text | not in the design | `engine/src/mailreconcile/rules.rs:1426-1449` holds `include_str!("../zybooks.rs")` and `("../vhl.rs")` | **New.** Deleting the files breaks its compile. P16 |
| F22 | The engine's own modules | old plan `:338-483` | No `relay.rs`, `sites.rs` or `credstore.rs` on `main`. No `runtime.rs`, no `history.rs` (the local model runtime is gone, `CLAUDE.md`) | As expected; the last two were the old plan's neighbours, not its inputs |

### 1.2 The app

| # | Relies on | Cited there | Today | Result |
|---|---|---|---|---|
| F23 | The allow-list copies `SUPPORTED_RUNTIMES`' guard | design `:235`, `:590` (`app/src/inference.rs:219`) | The file does not exist | **Gone.** The guard shape is now v0.4.4's `engine/tests/site_table.rs`. P4 |
| F24 | The wizard's logins panel and its lede | design `:569-571`; old plan `:966` (`app/static/index.html:131-141`) | The lede is built in script: `app/static/js/wizard.js:80`; the four fields, `:81-82` | Moved |
| F25 | `app/static/console.js` and `app/tests/static_assets.rs` | old plan `:970`, `:4445` | Neither file exists. The console is `app/static/js/`; its tests are `app/tests/ui_*.rs` | **Gone.** Every old-plan step that names them is void |
| F26 | A new console command `save_portal_login` and a Settings → Logins row | design `:326-337`; old plan `:338-483` | Not on `main`. v0.4.4 builds `source_sign_in`, `add_source`, `sources_status` and Settings → Sources | Changed. P7 |
| F27 | `discovery_argv` passes target names | design `:494-495` (`onboarding.rs:74`) | `app/src/onboarding.rs:74` (`--zybooks-target` `:77`, `--vhl-target` `:81`); `PENDING_TARGET`, `app/src/account.rs:32` | Holds |
| F28 | `slot_argv` passes `--log-dir` to `judge`, the model for `--session-dir` | design `:281-283` | `app/src/scheduler.rs:545-548`; the `coursework` step is `:529` | Holds |
| F29 | Delete my data removes what the relay keeps | not in the design | `delete_local_data` removes `data_dir` whole (`app/src/account.rs:1740`) | Holds if the sessions folder is inside `data_dir` (U5); T9d pins it |

### 1.3 The cloud

| # | Relies on | Cited there | Today | Result |
|---|---|---|---|---|
| F30 | `ingestHandler` and `pickZybooks` are where the per-source rules live | design `:466-479` | `cloud/supabase/functions/ingest-coursework/handler.ts`: `pickZybooks` `:74-111`, `ingestHandler` `:113-201` | Holds. T6 extracts three functions |
| F31 | `routeZybook`, `requireSuccess`, `parseAssignments`, `parseDashboard`, `parseDurationHours` are exported; `sectionMapping` is not | design `:500-504` | `parse_zybooks.ts:55`, `:86`, `:95`; `parse_vhl.ts:44`, `:62`. No `sectionMapping`. No completion reader in the cloud | Holds. T6 adds the missing ones |
| F32 | Every function gates with `requireActiveEntitlement` and sets `verify_jwt = false` | design `:370-373`, `:548-549` | `_shared/entitlement.ts:153`; `cloud/supabase/config.toml:101-105` (the reason) and `:106-165` (one block per function, all `verify_jwt = false`). The gate itself is not every function's: `stripe-webhook`, `mail-inbound`, `mail-process`, `mail-canary` and `google-callback` authenticate by signature, job token or nonce (`config.toml:104-105`, `:136-138`, `:151-161`). `ingest-coursework` does gate (`ingest-coursework/index.ts:1`, `:4`) | Holds for the coursework functions, which is all `/relay` needs; not for every function |
| F33 | No `relay` function exists | old plan `:338-483` | None under `cloud/supabase/functions/` | As expected |
| F34 | The migration is `20260918000100_relay.sql` | old plan `:338-483` | The newest file is `20261111000100_client_table_rights.sql` | Changed. P17 |
| F35 | Deno tests run with `--allow-net=127.0.0.1` and read the frozen references by relative path | design `:604-605`, `:519-521` | `.github/workflows/ci.yml:172`; `parse_zybooks_test.ts:13`, `parse_vhl_test.ts:6` | Holds |
| F36 | "No BOM ever travels on the wire" | design `:157-160` (`parse_zybooks_test.ts:23`) | The comment is at `parse_zybooks_test.ts:22-23` | Holds. T6 corrects it, as the design says |

### 1.4 The published pages

| # | Relies on | Cited there | Today | Result |
|---|---|---|---|---|
| F37 | The privacy page's three places | old plan `:4439-4441` (`site/privacy.html:24`, `:38`, `:108`) | The bullet is `:65`; the definition is `:83-84`; the page is version 2026-11-21 (`:48`); `PRIVACY_VERSION` is `app/src/account.rs:25` | Moved. Parked, §15 |
| F38 | A sentence about a site's own terms | design `:567-577` | Still none in the app (`app/static/js/wizard.js:80` is the storage lede only). The published terms now carry one: "zyBooks' and VHL's own terms restrict automated access to their sites; read them before you connect either" (`site/terms.html:74`), and `:69` says Knowlu uses "the zyBooks and VHL logins you saved on this computer" | Changed: the design's "no such sentence in the repository" is no longer true of `site/`. Parked, §15 item 6 |

### 1.5 What each task hands the next

The old scan also checked that what one task makes is what the next one takes. For the new task list that check is §6:
one table of every name a task builds against, with the task that makes it. The reviewer checks §6 against §8 first.

---

## 2. Where the design and the old plan no longer match, and what this plan decides

Each decision uses only what signed text settles: the design, the cloud design's ruling 4
(`docs/specs/2026-09-09-knowlu-cloud-design.md:490-522`), `CLAUDE.md`, `VISION.md`, the roadmap's rulings, and the
sources spec where it speaks about the relay by name. Where signed text does not settle a thing, it is a question in
§17 and the decision says which.

**P1. The slot.** *Was:* four steps (design `:64`). *Now:* six, `sync` first and `grades` before `ingest` (F1;
`CLAUDE.md`, "Command and app contracts"). *Decided:* the relay changes no step and adds none. `coursework` is still
the one step that reads the two sites, and `--session-dir` joins its arguments at `app/src/scheduler.rs:529`.
*Why:* the design's point was only that a run lives inside a slot, so nothing fetches while the laptop is closed. That
holds.

**P2. The table of hosts is v0.4.4's site table.** *Was:* `relay::PORTAL_SOURCES {name, hosts}` (design `:226-233`).
*Now:* `sites::SITES`, with `hosts` on each row (the v0.4.4 lane, unmerged, `engine/src/sites.rs:87-118`: zyBooks
`*.zybooks.com` at `:92`; VHL `www.vhlcentral.com` and `m3a.vhlcentral.com` at `:107`). *Decided:* `PORTAL_SOURCES` is
not built. The relay reads the rows that have a `login`. The first call's `client` block lists each such row's `id` and
`hosts`. *Why:* the roadmap says so (`roadmap:1513`), and the sources spec was written for it: the table "is the table
the relay's compiled-in host list becomes" (sources spec `:72-76`). C5-D2 still holds: the table is in the engine, and
the app imports it.

**P3. One rule for one address, and it is `sites::url_allowed`.** *Was:* the relay's own check in `relay.rs` (design
`:239-251`). *Now:* v0.4.4 built that rule, word for word from the design, as `url_allowed(site, url)` with
`host_matches` and `valid_host_pattern` (the lane, `sites.rs:128-182`). *Decided:* the relay calls it and holds no copy.
What the relay adds is **when** it is called: for every request and every redirect hop, before the login is read
(C5-D3). *Why:* two copies of the rule that guards a password can drift; one cannot.

**P4. The table's test is `engine/tests/site_table.rs`.** *Was:* a new `engine/tests/relay_allowlist.rs`, in the shape
of a runtime guard that no longer exists (F23). *Now:* v0.4.4's test already pins the rows, the pattern grammar, the
matching cases and the one-address rule, and its own header says the relay's test "can be this one" (the lane,
`engine/tests/site_table.rs:11-13`, `:80-232`). *Decided:* no `relay_allowlist.rs`. T2 adds the relay's two pins to
`site_table.rs`. That file is on the contract list from v0.4.4's T0 (v0.4.4 plan `:75-77`), so the edit is
`contract-engineer`'s.

**P5. Tests never loosen the rule.** *Was:* a test-only table row for `127.0.0.1`, and in the old plan a
`cfg(test)` switch that let `http` through (design `:583-587`; old plan `:1441`, as recorded in the pre-flight notes).
*Now:* `url_allowed` refuses an IP literal and anything but `https`, even where a pattern names the address, and a test
pins that (the lane, `sites.rs:158-186`; `site_table.rs:207`). `SITES` is a `static` with no test row. *Decided:*
- `sites.rs` gets no `cfg(test)` branch and no test row.
- Most relay tests never open a socket to a site. They use the sites' real host names and hand the relay a stand-in
  sender, the way `zybooks.rs` and `vhl.rs` are tested today (`HttpRequest` and `default_send`, `zybooks.rs:438`,
  `:487`; the injected opener, `vhl.rs:1053-1068`). The real rule runs unchanged in every one of them.
- The few tests that need a real socket and a real cookie jar (the replay of kept cookies, a redirect that sets a
  cookie) go through a crate-private entry that takes the check as an argument. The one public entry passes
  `sites::url_allowed`, and T2 pins that by reading the relay's source as text.
- **Every function that takes the check as an argument, `exec::perform` among them, is `pub(in crate::relay)`, or
  `#[cfg(test)]` where only tests call it** (review N6). So no module outside `engine/src/relay/` can hand the relay a
  check of its own, such as `|_, _| true`, and T2 also pins that no file outside that folder names one.

*Why:* a rule that is different under test is a rule the tests do not test. **`reviewer` reads this decision first:** it
replaces a mechanism the design names.

**P6. The login is read through `credstore::CredStore`.** *Was:* `wincred::read_credential` and a `Secrets` seam of the
old plan's own (design `:130-132`). *Now:* v0.4.4 puts every read behind one interface with a fake for tests and a
named "no store on this system" answer (the lane, `engine/src/credstore.rs:86-129`; v0.4.4 plan `:430-436`).
*Decided:* the relay takes `&dyn CredStore`. The target it reads is the one the vault names,
`coursework.<id>.credential_target`, exactly as today (`coursework.rs:718`); before a vault exists it is the target
the command line names. The relay never builds a target name itself. *Why:* `CLAUDE.md`: the engine "reads whatever
`credential_target` the vault names and never assumes that shape".

**P7. No Settings → Logins row and no `save_portal_login`.** *Was:* ruling R-C5-plan-4 has the relay build both, so
the pause has an exit a student can reach (design `:326-337`). *Now:* v0.4.4 builds that exit: Settings → Sources, with
"Sign in again" (`source_sign_in`) and "Add a source" (`add_source`) (v0.4.4 plan `:565-600`). *Decided:* the relay
builds neither. R-C5-plan-4 is met by v0.4.4, and P9 makes its last clause true ("closes the card on success").

**P8. The "sign in again" heads-up is v0.4.4's, unchanged.** *Was:* one `notice` through `info::open_info`, key
`login:<source>`, opened by `agent:knowlu.coursework`, titled "Your zyBooks password no longer works" (design
`:320-324`). *Now:* v0.4.4 files a `heads-up` with the key `login:<id>:<device>`, raised and cleared by one function,
`sites::apply_login_signal`, from one outcome per site (`Read`, `NoLogin`, `Refused`, `Failed`, `NoStore`), titled
"<name> needs you to sign in again on <device>" (v0.4.4 plan `:498-511`; sources spec `:488-507`, which lists each
difference from the design and why). *Decided:* the relay reduces each site to one of those five outcomes and calls
the same function. It opens and closes no item any other way. *Why:* a login is per computer and the vault is shared
across computers, so the item must name the computer; and the sources spec is the later text that speaks to exactly
this.

**P9. The pause, and its way out.** *Was:* a refused sign-in pauses the site until the student saves a new password
(design `:334-337`; its question 2 asks Quinn). The sources spec left the pause to the relay: "Until the relay, a site
that keeps refusing still gets a sign-in attempt on every run. The relay adds the pause" (sources spec `:622`), and
"when the relay adds its pause, Sign in again must close, or un-pause, this computer's item itself" (`:488-507`).
*Decided, and built to question 2's recommended "pause" without waiting for the answer (T9b):*
- A site is paused on this computer while this computer's `login:<id>:<device>` item is open. A paused site is not
  offered to the cloud, so no request goes to it, and the run says
  `<id>: session invalid (paused until you sign in again); nothing changed`. The line holds `session invalid`, one of
  `FAILURE_MARKERS` (`coursework.rs:1758-1770`), so the step WARNs and `rank_warnings` puts the line first instead of
  folding it into `(+N more)` (`:1791-1798`). Another computer's item never pauses this one.
- The pause ends when the student saves a login for that site in Settings → Sources. The save clears this computer's
  item, unless the check that follows the save was itself refused by the site (discovery's `outcomes` says `refused`,
  §6.1). Then the item stays and the site stays paused.
- Closing the item by hand also ends the pause. The next run then makes one attempt, and a refusal raises the item
  again. That is one attempt per deliberate act, never a loop.

*Why:* the design's words and the sources spec's, joined. If Quinn answers "retry every slot" after T9b has started,
that is a stop (§12, 13): the first and second bullets come out and nothing else changes.

**P10. How much is done comes from the cloud.** *Was:* the design's last message, `done`, "is exactly the body
`/ingest-coursework` answers today" (design `:78-81`), and the device reads no page (`:519`). *Now:* the device reads
completion figures out of the raw pages itself (F12), with readers in the two files this release deletes. *Decided:*
- The two completion readers move to the cloud with their tests (T6). `done` gains `completions`: a list of
  `{source, uid, earned, possible}`, the fields of `completion::VendorCompletion` (`engine/src/completion.rs:57-62`).
- `done` also gains `outcomes`: for each site, one of `read`, `refused` or `failed`. The device needs it for P8.
- **`refused` is the sign-in step's own rejection of the credentials, and nothing else:** zyBooks answering
  `success: false` at `/v1/signin`, or VHL serving its login form again in answer to the form post (or the page T0
  item 8 records instead, §12, 15). Every other "not
  signed in" shape is `failed`: a dashboard with no open enrollment (today `vhl.rs:1133`), an enrollment with no
  dashboard link (`:1146`), a login page with no usable form (`:1183`, `:1194`), a page whose shape changed, and a kept
  session still dead after one fresh sign-in. `failed` raises no item and pauses nothing (sources spec, the outcome
  table after `:527`, its `Failed` row at `:541`); its warning still holds `session invalid` or `fetch failed`, so the
  runner log shows it. This rests on U10.
- *The cost, stated:* v0.4.4 maps every `SourceError::NotLoggedIn` to `Refused` and raises the heads-up for it
  (sources spec `:529`, `:539`). Under the relay only a rejected sign-in raises it. The reason is P9: a raised item
  pauses the site, and a pause on a page that changed shape would outlast the deploy that fixes the page, and a pause
  between terms would outlast the student's next enrollment, until they re-saved a password that was never wrong.
- The first three keys of `done` stay byte for byte what one `/ingest-coursework` call answers, and T7b's equality test
  compares exactly those.
- The device checks each figure before it uses one: the `source` is a site the run asked about, the `uid` starts with
  that site's prefix, and both numbers are finite and not negative. A figure that fails is dropped and named.

*Why:* ruling 4, in Quinn's signed words: "The device knows no login flow, no URL and no parser" (cloud design
`:490-522`; design `:649`). A completion reader is a parser. Keeping it on the device would also break this release's
own proof: a site that changes its page would still need an app update. **`reviewer` reads this second:** it changes a
sentence of the signed design, by the ruling the design is built on. Question 9 puts it to Quinn in one line.

**P11. A task's link, if v0.4.7 is on `main`.** v0.4.7 adds `zybooks::links` and `vhl::links` to the same two files
and decides "the device never takes a link from the server's reply", because a wrong or hostile server could then
write a link (`docs/specs/2026-12-02-open-on-a-task-design.md:105-130`). After the relay the device has no reader left
to take it from. *Decided, on question 9's recommended answer:* the link readers move to the cloud beside the
completion readers, `done` gains `links` (`{uid, link}` pairs), and **the check stays on the device**: every link must
pass v0.4.7's own form check and match the site's own host patterns before it is written, or it is dropped. A server
can then write only a link to the site the task came from. If v0.4.7 is not on `main` when T9c starts, none of this is
built and the lane that lands second folds it. *Why it is a question:* it reverses a decision in a note newer than
ruling 4. Neither text is wrong; they were written for different worlds.

**P12. The local path goes, and a vault with no account says so.** *Was and now:* a vault with no account reads the
sites on the device (`collect`, `coursework.rs:1696-1753`, chosen at `:1936`). The design deletes that path (design
`:516-518`). *Decided:* after T12, `coursework` on a vault that resolves no cloud client prints
`coursework: no account on this vault; nothing changed`, exits 0 and changes nothing (the old plan's line, old plan
`:3974-3983`). *Why:* ruling 3, as the design applies it (design `:547-552`); `CLAUDE.md`: no account is "a named
outcome, never a failure". Whether a "This computer only" vault still resolves a client is `unverified` (U2).

**P13. What else leaves `coursework.rs`, and the new test seam.** `coursework_request` (`:945`), `FetchedSource`
(`:912`) and the POST half of `post_coursework` (`:976-1022`) lose their last caller, and a dead function is a warning,
which is not green (F11). *Decided:* all three go in T12. The reply decoder stays as `decode_coursework_reply`,
answering `PostCourseworkResult` (`:968`) as today (design `:80`). The test seam changes with them: where a test
injects a `Fetcher` today (`:664`), it injects **what the relay answered**. `main_with_sources` keeps its name and
loses its fetcher argument; it gains one that stands in for the relay's `done`. §9 says where each test goes.

**P14. Discovery.** *Was:* `coursework-discover` gains `--cloud-base`, `--anon-key` and `--session-target`, which the
wizard fills before a vault exists (design `:491-504`). *Now:* v0.4.4 adds a second caller: "Sign in again" checks a
new login by running `coursework-discover --<id>-target <target>` with no vault (v0.4.4 plan `:574-577`). *Decided:*
- The three flags are built as designed. With `--vault`, discovery resolves its client from the vault as `coursework`
  does, and the flags are not needed.
- v0.4.4's check runs with no `--vault` (v0.4.4 plan `:574-577`). T10 adds `--vault` to it (§3.3), so it then needs
  none of the three flags. The wizard, which has no vault yet, passes the three flags.
- With no client, discovery answers its usual one JSON object with one line in `errors` for each site asked about, and
  exits 0.
- `/relay` is gated with `requireActiveEntitlement`, as `/ingest-coursework` is (design `:548-549`; F32). So discovery
  now needs a signed-in account with a live
  membership or trial. Whether the wizard has one at the logins panel is `unverified` (U1), and T0 reads it before T10
  is dispatched.

**P15. The site row loses `reader`.** The sources spec left this to the re-cut: "Whether it deletes them, or keeps them
as a fallback, is the re-cut's call" (sources spec `:171-180`). *Decided:* the device readers are deleted
(`roadmap:1508-1509`), so the row's `reader` field and the `Reader` enum (the lane, `sites.rs:56-59`) go with them. The
relay's sites are the rows with a `login`. *Why:* a field that names a reader the device no longer has would be read as
a promise. T13 changes the two tests that pin it (§9.4).

**P16. The mail tripwire is re-pointed, not dropped.** `feed_creators_hold_the_feeds_and_nothing_else`
(`engine/src/mailreconcile/rules.rs:1426-1449`) proves that each feed's notes carry `created_by: "<id>"`, by reading
the two reader files as text. *Decided:* T11 points it at the cloud parsers, where each feed's value now lives alone
(`parse_zybooks.ts:195`, `parse_vhl.ts:146`). **The needle changes too, not only the file.** Today it is Rust,
`created_by: "<value>".to_string(),` (`rules.rs:1441`); the TypeScript lines read `created_by: "zybooks",` and
`created_by: "vhl",`. An `include_str!` swap with the old needle would fail for good. The property pinned does not
change: each feed's parser writes its own value. One consequence to name: the engine's tests then read files under
`cloud/` (`include_str!("../../../cloud/supabase/functions/ingest-coursework/parse_zybooks.ts")` from
`engine/src/mailreconcile/`), as T13's re-pointed `site_table.rs` test does (§9.4).

**P17. The migration.** *Decided:* one new file, stamped after every file on `main` on the day T7a is built (today that
means after `20261111000100`; F34). The table is the design's, unchanged (design `:407-425`). It is applied to staging
by the main session and never by a subagent. It is applied to production only on Quinn's word (§14).

**P18. The published words are parked.** *Was:* the roadmap's row has this release carry the privacy bump B3, with
`account.rs` for the version (`roadmap:615`, `:685`, `:1521`, `:1527`); the old plan's Task 11 rewrites the page and
its H6 adds a sentence to the wizard, both held for Quinn and the lawyer (old plan `:4437-4500`, `:959-991`).
*Decided:* none of that is built here. §15 holds the drafts. *Why:* Quinn's second steer. One fact for the pre-pilot
pass: from the day this release ships, two published sentences describe the old mechanism (§15, items 1 and 2).

**P19. One folder, no new command.** *Decided:* the relay is `engine/src/relay/`, seven small files (`mod`, `step`,
`fill`, `reply`, `session`, `exec`, `run`), so that tasks have
disjoint files (§7). C5-D7 holds: there is no `relay` subcommand; `coursework` and `coursework-discover` call the
library (design `:532-536`).

**P20. `/ingest-coursework` stays up and answers what it answers today.** Every shipped build posts to it. The design
keeps it (`:488-489`, `:624-625`). T6 rewrites its handler in terms of three extracted functions and its own test suite
must pass unedited.

**P21. The "device knows no site" scan allows the table.** The old plan's new test lets vendor host names appear only
in `relay.rs` (old plan `:4312-4342`). *Decided:* the allowed files are `sites.rs`, and `links.rs` if v0.4.7 is on
`main` and keeps its opening-only pattern (v0.4.7 plan `docs/plans/2026-12-02-v047-open-on-a-task-plan.md:321-323`).
No other file under `engine/src/` may name a vendor host, a vendor form field or a vendor page marker.

**P22. A saved login discards that site's kept sign-in.** *Was:* the design keeps a site's cookies and token between
slots and signs in again "only on expiry" (design `:313-318`). It was written when a login could not be changed after
setup; ruling R-C5-plan-4 and v0.4.4 then added a way to change one. *The gap:* a student who saves a different login
for a site (a new password, or another account) would keep being read through the old sign-in until it expired, so the
list could be the old account's. *Decided:* saving a login for a site in Settings → Sources removes this computer's
kept sign-in for that site before the check runs, through one engine function, `relay::session::forget(dir, id)`
(T3 makes it, T10 calls it). The check that follows a save takes no `--session-dir`, so it always tests the login
itself and never a kept cookie (§6.2).
- **A run already in flight cannot write the old sign-in back.** A slot's `coursework` run holds the old sign-in in
  memory for up to 10 minutes and saves at its end (design §4). So `forget` does not only delete: it replaces the
  site's record with an empty marker that holds no cookie and no capture, written even where no record existed, and
  `Store::save()` writes a site's record only if that site's file is byte for byte what `open` read (or was absent and
  is still absent). A forget during the run changes the file, so the run's save writes nothing for that site and names
  one line. `open` reads the marker as no kept sign-in. The window left is the moment between `save`'s re-read and
  its write; T3's report says how it closes that window, if it can. With no `--session-dir`, or on a system with no
  sealing, nothing is on disk and `forget` writes nothing.

*Why:* a kept sign-in belongs to the login that made it. **`reviewer` reads this
third:** it is behaviour the design does not state, added because a later release made the case possible. Signed text
does not settle it, so it is question 12; T3's `forget` is built either way, and T10's call to it waits for the answer.

---

## 3. What is underneath: v0.4.4's table and credential seams, and the landing order

### 3.1 The landing order this plan assumes

Five releases are being built on branches that are not on `main`: v0.4.3, v0.4.4, v0.4.6, v0.4.7 and v0.4.8 (the
dispatch of this plan, 2026-12-02). Each has its documents on `main`: v0.4.3's note and plans
(`docs/specs/2026-12-01-v043-shown-design.md`; `docs/plans/2026-12-01-v043-*-plan.md`), and the plans
`docs/plans/2026-12-02-v044-sources-in-the-console-plan.md`, `…-v046-new-semester-core-plan.md`,
`…-v047-open-on-a-task-plan.md` and `…-v048-calendar-own-things-plan.md`. `HANDOFF.md:30-34` names only v0.4.3's two
branches as being built, and says the v0.4.4 and v0.4.6 plans "are being written"; it is older than the dispatch.

- **v0.4.4 must be on `main` before wave 1 starts.** Every device task here builds on its files. The roadmap's row
  says the same (`roadmap:615`). T0 checks it by name, file by file (§8).
- **v0.4.3 lands before v0.4.4** (v0.4.4's pages branch from it, v0.4.4 plan `:623-625`), so it is under this release
  too. Nothing here reads a v0.4.3 file.
- **v0.4.7 is assumed on `main` before T9a**, because it edits the same three files this release rewrites or deletes:
  `zybooks.rs`, `vhl.rs` (its T5a) and `coursework.rs` (its T5b) (v0.4.7 plan `:574-670`). If it is not, T9a to T9d
  and T12 proceed without the link work, and v0.4.7 rebases onto a `coursework.rs` with no fetchers: its T5a and T5b
  are then re-cut as cloud work under P11. T0 records which case holds.
- **T1 meets v0.4.7 earlier, in wave 1.** T1 moves four encoders and their tests out of `zybooks.rs` and `vhl.rs`;
  v0.4.7's T5a adds link readers to the same two files, in other functions. Wave 1 does not wait for v0.4.7. Whichever
  of the two lands second is rebased by `integrator` onto the other, and its report names the hunks that met.
- **v0.4.6 and v0.4.8** touch `coursework.rs` only at the map cards (v0.4.6 plan
  `docs/plans/2026-12-02-v046-new-semester-core-plan.md:624-629`), and `app/src/main.rs:270`, `scheduler.rs` and
  `sources.js` on other lines (v0.4.8 plan `docs/plans/2026-12-02-v048-calendar-own-things-plan.md:302`, `:323`,
  `:681`). Either order works; `integrator` rebases.
- No task here waits for a tag (Quinn's third steer).

### 3.2 What v0.4.4 gives, and how the relay uses each

| v0.4.4 builds | Where | The relay's use |
|---|---|---|
| `sites::SITES`, `Site { id, name, hosts, login, … }`, `site(id)` | the lane, `sites.rs:17-45`, `:87-121`; API fixed at v0.4.4 plan `:364-388` | The compiled-in host table (P2). The relay's sites are the rows with a `login` |
| `sites::url_allowed`, `host_matches`, `valid_host_pattern` | the lane, `sites.rs:128-186` | The one rule (P3), called per request and per hop |
| `engine/tests/site_table.rs` | the lane, `:80-309`; on the contract list (v0.4.4 plan `:75-77`) | The table's test (P4). T2 adds to it; T13 changes it when the readers go |
| `credstore::CredStore` (`read`, `write`, `exists`, `delete`), `Secret`, `Credential`, `CredError` with `NotFound` and `NoStore`, `system()` | the lane, `engine/src/credstore.rs:39-132` | Every login read (P6). `NotFound` becomes the outcome `NoLogin`; `NoStore` becomes `NoStore` |
| `cloudmodel::resolve_with(vault, store)` | v0.4.4 plan `:467-471` | How `coursework` and discovery get a client, so a test's fake store decides the path |
| `sites::RowOutcome` and `sites::apply_login_signal` | v0.4.4 plan `:498-506` | The one way a `login:` item is raised or cleared (P8) |
| `source_issues::PREFIXES` gains `login:` | v0.4.4 plan `:498`; today `engine/src/source_issues.rs:22` has three | Nothing to add |
| `sites::status(vault, device, store)` | v0.4.4 plan `:515-519` | It already answers "is this computer's item open". The pause (P9) reads the same fact through the same helper |
| `source_sign_in`, `add_source`, `sources_status` in `app/src/sources.rs` | v0.4.4 plan `:565-600` | The pause's way out (P7, P9). T10 adds the un-pause and gives the check its `--vault` |
| `credentials::is_own_login_target` | v0.4.4 plan `:441-445` | Unchanged. The relay never writes a login |
| Delete my data removes every site row's login | v0.4.4 plan `:604-610` | Unchanged. The kept sign-ins go with the profile folder (F29) |
| `entitle::app_data_base()`, a base on macOS | v0.4.4 plan `:676-679` | Where the app's data folder is on a Mac, and so where `--session-dir` points (§4) |

**The lane is not finished.** As read, it has `sites.rs`, `credstore.rs`, `site_table.rs` and the `coursework.rs`
callers through its T4b (`reader_rows` at the lane's `coursework.rs:679`, `collect_cloud_with` at `:1088-1097`,
`discover_json_with` at `:1646`, `main_with_store` at `:1925`). `RowOutcome`, `apply_login_signal`, `status` and
`app/src/sources.rs` were not found in it yet. They are cited from the v0.4.4 plan and are `unverified` as built (U3).

### 3.3 What this release changes in v0.4.4's files

Four edits, all after v0.4.4 is on `main`:
- `engine/src/sites.rs`: `Reader` and the `reader` field go (P15, T12). One small function is added that clears this
  computer's `login:` item on the student's own act (P9, T10).
- `engine/tests/site_table.rs`: T2 adds two pins; T13 removes the reader pins and re-points one (§9.4).
- `app/src/sources.rs`: the check passes `--vault`; a successful save clears the item (T10).
- `engine/tests/coursework_names.rs` (v0.4.4's T1 pin, v0.4.4 plan `:314-317`): its injected fetchers become an
  injected relay answer; the step names it pins do not change (T9a).

---

## 4. On a Mac

The roadmap asks the re-cut to say what the kept sign-ins and the browser string are on a Mac (`roadmap:1514`), and
holds the relay to the portable rule: a new path goes through the one base, and a new system call sits behind a seam
with a named answer where the system lacks it (`roadmap:1075-1080`).

**What signed text settles.**
1. **Where.** On a Mac, app data is under `~/Library/Application Support/knowlu/` (sources spec `:764-782`, answered by
   Quinn; built as `entitle::app_data_base()`, v0.4.4 plan `:676-679`). The engine never builds the sessions path: the
   app passes `--session-dir <data_dir>/sessions` (design `:281-283`). So the folder needs no new decision.
2. **No login can be read on a Mac yet.** The credential store off Windows answers "credential store unavailable on
   this platform" (v0.4.4 plan `:430-433`). So before v0.4.23 a Mac build reduces every site to `NoStore`, sends no
   request to a site, and has no sign-in to keep.
3. **The M-03 plan settles nothing here.** It adds a macOS test job for the engine
   (`docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md:1-70`) and does not mention the relay, a session store or
   a browser string.

**What this plan builds on that.**
- The sealing of the kept sign-ins sits behind one seam (T3). On Windows it is DPAPI, as designed (design `:287-293`).
  On any other system the seam answers "no sealing on this platform", **nothing is written to disk**, and the run keeps
  its sign-ins in memory only, which is what the design already does with no `--session-dir` (design `:283-284`). The
  engine's tests for this half run on the macOS job.
- Nothing in the relay names a Windows path, and the one Windows call is in one file.

**What signed text does not settle. Two questions (§17, 7 and 8).**
- **What seals the kept sign-ins on a Mac.** DPAPI does not exist there, and whether the engine, a separate program
  from the app, can read the Keychain is not known until the signed-build spike (`roadmap:1058`, as read).
  Recommendation: decide it in v0.4.23's spec, after the spike. v0.4.23 must fill the seam before a Mac build ships;
  §15 carries that forward.
- **The browser string.** The cloud composes it, not the device (design `:98`, `:446`). Today it names Windows
  (`zybooks.rs:42`, `vhl.rs:47`), and two tests hold it to "an honest identifying string" (`zybooks.rs:1262`,
  `vhl.rs:1311`). On a Mac the same words would not be honest. Recommendation: the first call's `client` block carries
  the system's name, and the plan composes the string from it; on Windows the bytes are today's. This costs one field
  now and no relay change at v0.4.23.

---

## 5. The design's five questions, Draft E, and what was filed with the relay

### 5.1 The five questions the design leaves to Quinn (design `:609-617`)

Each is asked in §17 with the design's recommendation, which this plan keeps. None holds work: all five are built to the
recommendation, and a different answer after the task has started is a stop (§12, 13). The last column names the task
a different answer would change.

| # | Question | Recommendation | The plan is built to | Holds, or would change |
|---|---|---|---|---|
| 1 | Keep a raw page after the run, or not at all | **Not at all.** The issue report already carries a page to a person, with consent | Zero. A different answer is a table, a purge and a privacy sentence, and is not in this plan (old plan `:4809-4811`) | T7a |
| 2 | A refused sign-in: pause the site, or try again every slot | **Pause** (P9) | Pause | T9b |
| 3 | VHL's hosts: the two exact hosts, or `*.vhlcentral.com` | **The two exact hosts**, as ruling 4 names them, **unless** v0.4.7's check U4 finds a student's VHL dashboard on another host (v0.4.7 plan `:321-323`). Then widen, before any build: with two exact hosts the relay would refuse that student's dashboard, where today's reader fetches it unchecked | Two exact hosts | T0 reads U4 |
| 4 | How long a kept zyBooks token is used | **12 hours** | 12 hours; the proof measures the real lifetime (§11, step 4) | T8a |
| 5 | The run's time budget | **10 minutes**, half the scheduler's 20 (`app/src/scheduler.rs:28`) | 10 minutes | T5 |

A note on question 3 for the reviewer. The widening is also a rule-1 matter: if `m3a` is one group of schools' host
and not every student's, two exact hosts would need hand-editing for a second student. Nothing read here says which it
is (U4).

### 5.2 Draft E

The roadmap lists Draft E, "the relay first", to record ruling 30 (`roadmap:146-147`, `:1138`), and has it signed
before this re-cut (`roadmap:615`, `:2273`). It is not written. The v0.4.4 plan treats it as parked with A and C (v0.4.4
plan `:43-69`), but Quinn's answer named only A and C (`HANDOFF.md:39-43`).

- **What the drafter was asked to read, read here.** The roadmap left open whether the cloud design's stage ruling
  needs a marker (`roadmap:1138`). It does. The signed cloud design puts C5 under Launch: ruling 10's Launch bullet
  says "It holds C5, the relay fetch (its pre-flight re-run first)" (`cloud design:624-628`), and ruling 5 carries a
  marker to the same effect (`:524-531`). `HANDOFF.md:587-590` files it there too. Draft E moves it ahead: a marker on
  each, nothing else. `VISION.md:237-238` says the relay ships before Launch, which stays true.
- **The question (§17, 6):** does Draft E follow A and C, built on ruling 30 now and signed in the pre-pilot pass?
  **Recommendation: yes.** Ruling 30 is Quinn's own, the relay changes no signed promise to a student, and waiting
  would hold twenty tasks for a marker.
- Until Quinn answers, wave 1 and wave 2 may start: they add files and delete nothing. **T12, the deletion, does not
  merge before the answer** (§12).

### 5.3 What was filed with the relay under Launch, and what comes forward

`HANDOFF.md:587-590` files three things with the relay. The old plan adds two more that only make sense with it.

| Item | Comes forward? | Where |
|---|---|---|
| The pre-flight, re-run | **Yes.** Done | §1 |
| The old plan's consent question 15(d): one wrong password on purpose, on one of Quinn's own accounts (old plan `:4776-4788`) | **Yes**, re-cut. The repair goes through Settings → Sources, not a Logins row | §11 step 5; §17, question 10 |
| The two-desktop session's G1 to G4 | **Not found.** No tracked document under `docs/` or `HANDOFF.md` defines them (the G2 to G4 at `HANDOFF.md:469-471` are the mail work's). Recommendation: they stay with two-desktop, which stays at Launch (`roadmap:2364`), unless one of them names the relay | §16, U7 |
| The old plan's blocking measurement 15(c): how long each site's sign-in really lasts (old plan `:4759-4775`) | **Yes** | §11 step 4 |
| The old plan's deferred minors M1 to M8 (old plan `:4831-4842`) | **Yes, as written.** Each is still deferred for its stated reason. M2's "10 MiB body cap" is stale: the design's cap is 16 MiB and is measured on staging (design `:193`) | S2 (§8) |
| "Privacy bump #2" (`HANDOFF.md:597`) | No. It is its own Launch item | §15 |
| Two-desktop's ask of this plan: `/relay` carries the device token and answers `409 not this computer's turn` (`docs/specs/2026-09-25-two-desktop-design.md:671-674`) | **No.** Two-desktop is not built and stays at Launch (`HANDOFF.md:591-596`). One cost to record for its plan: that ask assumed "`/relay` has no old clients" (`:673-674`). Once this release ships it has some, so the check must let a build with no device token through, or wait for a minimum version | §16, U7 |

---

## 6. The interfaces every task builds against

Names and behaviour are fixed here so that tasks in one wave compile together. Private helpers and derives are each
task's own. A task that finds it must change a row stops and says so (§12).

### 6.1 On the wire (`POST /relay`)

The design's shapes stand (design `:69-76`, `:93-103`, `:146-152`). The re-cut's changes are marked.

| Message | Shape | Made by | Used by |
|---|---|---|---|
| First call | `{protocol: 1, job, run: null, client}`. `job` is `coursework` or `coursework-discover` | T5 | T7a |
| `client` | `sources`: for each site offered, `{id, hosts, config, session}`; `timezone`; **new:** `system`, `windows` or `macos` (§4, question 8). `config` is `redact`'s output. `session` is the expiry report of T3: per site the cookie count, how many are session cookies, the earliest expiry among the rest, and the names of live captures with their expiries, and no value, no cookie name and no domain (design `:85-89`, `:652`) | T5, T3 | T7b, T8a, T8b |
| A batch | `{run, steps: [Step]}`, one to eight steps | T7a (the shape), T7b (the steps in it) | T5 |
| `Step` | design `:93-115`, unchanged: `id`, `source`, `method` (`GET` or `POST`), `url`, `headers`, `body` (one of `json`, `form`, `text`, or none), `capture`, `follow_redirects`, `max_bytes` | T8a, T8b | T1, T4 |
| Results | `{protocol: 1, job, run, results: [StepResult]}` | T5 | T7a |
| `StepResult` | design `:146-180`: on success `id`, `ok`, `status`, `final_url`, `redirects`, `headers` with every `Set-Cookie` removed, `body` or `body_b64`, `bytes`, `captured`, `elapsed_ms`; on failure `ok: false` and `error {code, detail, host}` from the closed set of eight codes. **Changed (C1):** `final_url`, every `redirects[].location` and every header value are scrubbed as the body is | T1, T4 | T7b, T8a, T8b |
| `done`, job `coursework` | `{assignments, warnings, proposals}` as today, **plus** `completions` and `outcomes` (P10), **plus** `links` if v0.4.7 is on `main` (P11) | T7b, T6 | T9a, T9b, T9c |
| `done`, job `coursework-discover` | `{zybooks, vhl, errors}`, today's printed shape (design `:81-82`), **plus** `outcomes`: one of P10's three words, `read`, `refused` or `failed`, for each site asked about (review N2). `errors` stays free text for the student; nothing decides on it. The wizard reads `zybooks`, `vhl` and `errors` by key from a parsed `Value` (`app/src/onboarding.rs:32-58`, `:63-69`), so the extra key changes nothing there | T7b, T8a, T8b | T10, which reads only `outcomes` |
| Out of step | `409 relay run out of step` (design `:218-220`) | T7a | T5 |

### 6.2 In the engine

| Name | Task | Behaviour |
|---|---|---|
| `engine/src/relay/` with `mod.rs`, `step.rs`, `fill.rs`, `reply.rs`, `session.rs`, `exec.rs`, `run.rs` | T1 makes the folder and all seven files, empty but declared, in its first commit | P19 |
| `relay::step::Step`, `Body`, `Capture`, `parse_step` | T1 | Reads one step from JSON. Refuses a method other than `GET` or `POST`, a body with two forms, an unknown key, and a `source` that is not a site row with a `login` (`bad_step`, `unknown_source`) |
| `relay::fill::fill(step, secrets, captures) -> Filled` | T1 | The three placeholder forms and nothing else, into the five positions, each with its own encoding (design `:119-128`). Refuses a header value that would hold CR or LF. `Filled` carries the request and the list of secrets used, and its debug print shows neither |
| `relay::fill::{scrub, quote, quote_plus, json_escape_ascii}` | T1 | Moved from `zybooks.rs:521-558` and `vhl.rs:558-574` with their tests; same bytes out |
| `relay::reply::shape(raw, filled, step) -> StepResult` | T1 | Strips `Set-Cookie`; runs `scrub` with `Filled`'s secrets (each login half and each capture that was filled in) **and every capture this step takes, in every form `scrub` knows** (review N1: a site may answer the token in a header or a second body field as well as at the pointer) over the body, `final_url`, every `redirects[].location` and every header value, not only the body (C1); replaces a `redact` capture at its JSON pointer and re-serialises, as before; passes the bytes untouched, BOM included, when no capture fired and no secret is present; `too_large` with no body; `body_b64` for bytes that are not UTF-8 (design `:154-180`). No header is marked secret beyond `Set-Cookie`: the design strips "any header the source's table marks secret" (design `:154-155`), and v0.4.4's `Site` has no such field (v0.4.4 plan `:365-375`) |
| `relay::session::Store` | T3 | `open(dir: Option<&Path>, id)`, `report()`, `observe(set_cookie_line, origin)`, `capture(name, value, ttl)`, `replay_into(jar)`, `save()`. With no `dir`, or on a system with no sealing, nothing touches the disk. `report()` is the expiry report of §6.1's `client` row and never holds a value (design `:303-311`, `:652`). The sealed record's JSON goes through `ledger::dumps_value` before it is sealed. `save()` writes a site's record only if that site's file is byte for byte what `open` read, so it never resurrects a forgotten record (P22). Beside it, `forget(dir, id)` replaces one site's record with an empty marker and touches no other site's (P22) |
| `relay::session::Seal` | T3 | The seam of §4: Windows seals with DPAPI, current user, no prompt; elsewhere a named "no sealing on this platform" |
| `relay::exec::Sender` | T4 | A trait with one method: perform one filled step for one site and answer a raw response or a coded failure. The real one owns one `ureq` agent and one jar per site per run, follows redirects itself to five hops, and calls the check before each request and each hop (design `:109-115`, `:189-190`) |
| `relay::exec::perform(step, site, store, sessions, sender, check, deadlines)` | T4 | **Order is the contract:** check the address, then read the login, then fill, then send. A refused address reads no login. `pub(in crate::relay)`: `run.rs` is its one caller outside tests (P5, review N6) |
| `relay::run::run(client, job, offer, store, session_dir) -> Outcome` | T5 | The only public entry. Passes `sites::url_allowed` as the check (P5). Drives batches to `done`; enforces the budgets of design `:184-195`; never returns an error for a named outcome |
| `relay::run::Outcome` | T5 | `Done(value)`, `Unavailable(label)` (the cloud could not be reached, or said 401 or 402), `Abandoned(reason)` (a budget, a 409, a refused step the plan could not recover) |
| `coursework::decode_coursework_reply` | T9a | Today's decoder under the design's name (P13) |
| `coursework --session-dir <dir>` | T9d | Passed by `slot_argv` (P1). Without it nothing is kept on disk |
| `coursework-discover --cloud-base --anon-key --session-target` | T10 | P14 |
| `sites::clear_own_login_item(vault, id, device, ctx, journal)` | T10 | Clears this computer's `login:<id>:<device>` item, as the student, journal first. Clears no other computer's |

### 6.3 In the cloud

| Name | Task | Behaviour |
|---|---|---|
| `ingestZybook`, `ingestVhl`, `finishSource` in `ingest-coursework/handler.ts` | T6 | The three functions the design extracts (design `:466-479`). `ingestHandler` is rewritten in terms of them and answers the same bytes |
| `sectionMapping` in `parse_vhl.ts` | T6 | The one predicate the parser and the discovery rows share (design `:500-504`) |
| `completions(payload)` in `parse_zybooks.ts`, `completions(html)` in `parse_vhl.ts` | T6 | Ports of `zybooks.rs:340` and `vhl.rs:305`: same figures, same uids, nothing for a page that is not what it should be |
| `links(…)` in both parsers | T6, only if v0.4.7 is on `main` | Ports of v0.4.7's two readers (v0.4.7 plan `:577-587`) |
| `relay_runs` | T7a | The design's table (design `:407-425`), RLS to the account's own rows |
| `relay/protocol.ts`, `handler.ts`, `db.ts`, `index.ts` | T7a | The protocol, the budgets, the sweep, the 409, the gate. `protocol.ts` also types the site-plan interface `{name, version, start, next}` (design `:375-377`), so T7b, T8a and T8b build against it in parallel |
| `relay/plans/mod.ts`: `PLANS`, `SOURCE_PLANS`, `courseworkPlan`, `discoverPlan` | T7a (stubs), T7b | T7a ships `PLANS` with two job-plan stubs that end a run at once with one `fetch failed` warning per site. T7b replaces them with the composite driver of ruling R-C5-plan-3 (design `:379-401`), which calls T6's three functions as each body arrives (design `:466-482`). It imports `./zybooks.ts` and `./vhl.ts` by name; T7a ships each as a stub that retires its site with one `fetch failed` warning, and T8a and T8b replace them |
| `relay/plans/zybooks.ts`, `vhl.ts` | T8a, T8b | Each exports `{name, version, start, next}` and knows nothing of the other (design `:375-377`) |

---

## 7. Waves

| Wave | Tasks | In parallel | Waits for |
|---|---|---|---|
| 0 | T0 | no | v0.4.4 on `main` |
| 1 | T1, T2 (its second pin only), T3, T6, T7a | yes, once T1's first commit (the empty folder) is on the lane | T0 |
| 2 | T4, T5 (with T2's first pin), T7b, T8a, T8b | yes | T4: T1, T3. T5: T1. T7b: T6, T7a. T8a and T8b: T6, T7a |
| 3 | S1 (the main session puts the function and table on staging), then T9a, T9b, T9c, T9d in that order | no | T4, T5, T7b, T8a, T8b; question 9 answered |
| 4 | T10, T11 | yes | T9d; U1 read; question 12 answered (it holds only T10's call to `forget`) |
| 5 | T13, then T12, in one pull request | no | T10, T11; S2; question 6 answered |
| 6 | T14, T15, then the live proof | T14 beside T15 | T12 |

**Files that force an order.**
- `engine/src/coursework.rs`: T9a, T9b, T9c, T9d, then T10, then T12. One writer at a time.
- `engine/src/relay/mod.rs`: T1 only. Every other relay task writes one file of its own.
- `engine/tests/site_table.rs`: T2's second pin, then its first (with T5), then T13. All `contract-engineer`.
- `engine/src/sites.rs`: T10 (adds one function), then T12 (removes `Reader`).
- `engine/src/main.rs`: T9d (`--session-dir`), then T10 (discovery's flags).
- `app/src/sources.rs`: T10 only. `app/src/scheduler.rs` and `app/tests/scheduler.rs`: T9d only.
  `app/src/onboarding.rs`: T10 only. `app/tests/account.rs`: T9d only (one test).
- `cloud/supabase/functions/ingest-coursework/**`: T6, then T12 (comments only, §9.5).
  `cloud/supabase/functions/relay/**`: T7a, then T7b (`plans/mod.ts`), T8a (`plans/zybooks.ts`) and T8b
  (`plans/vhl.ts`), one file each over T7a's stubs.
- `engine/Cargo.toml`: T3 (one feature), then T12 (one comment).

**Files other releases change.** `coursework.rs` (v0.4.4, v0.4.6, v0.4.7), `zybooks.rs` (v0.4.4's T4b and T5, and
v0.4.7's T5a), `vhl.rs` (v0.4.7's T5a only: v0.4.4 does not edit it, v0.4.4 plan `:411`, `:537`; v0.4.7 plan
`:607-608`), `app/src/scheduler.rs` (v0.4.8), `sources.js` (not edited here at all), `app/src/main.rs` (not edited
here: the relay adds no console command). §3.1 gives the order.

**Branches.** One lane branch, `feat/v0410-relay`, cut from `main` after v0.4.4 lands. Each task works on its own
branch off the lane and merges into it after its review. The cloud tasks (T6, T7a, T7b, T8a, T8b) may merge to `main` on
their own as they pass: they add a function no shipped build calls and leave `/ingest-coursework` answering the same
bytes.

---

## 8. The tasks

Every task: `cargo build --workspace` and `cargo test --workspace` from the root at 0 warnings (the one accepted line
aside), or the Deno suite for a cloud-only task (`ci.yml:172`'s command). No task edits `engine/tests/fixtures/**`.
No test leaves the machine: a test that needs a server binds `127.0.0.1:0` and serves itself. A task marked **CR**
goes to `contract-reviewer` as well as `reviewer`.

### T0. The reads — the main session

No code. Each answer is written into the lane's progress file before wave 1.
1. v0.4.4 is on `main`: `engine/src/sites.rs`, `engine/src/credstore.rs`, `engine/tests/site_table.rs`,
   `app/src/sources.rs` exist, and §3.2's names are there with the shapes the v0.4.4 plan fixes (`:364-388`, `:498-519`,
   `:565-600`). A name that differs is corrected in §6 before any dispatch (U3).
2. Whether v0.4.7 is on `main` (`engine/src/links.rs`; `zybooks::links`). Record the case for P11 and §3.1.
3. v0.4.7's U4: does VHL's dashboard host vary between students (question 3).
4. U1: when the wizard's logins panel runs discovery, does the account hold a live membership or trial? Read
   `app/src/onboarding.rs:95` and its callers, and the wizard's step order.
5. U2: does a "This computer only" vault resolve a cloud client (`cloudmodel::resolve`, `cloudmodel.rs:164`)?
6. U5: is `<data_dir>/sessions` inside the folder `delete_local_data` removes (`app/src/account.rs:1740`)?
7. Quinn's answers to §17, as far as they are in.
8. U10: what v0.4.4's two wrong-password checks found (C17 and C18, v0.4.4 plan `:296-305`): does each site answer a
   wrong password in the page, or with an HTTP status? T8a's and T8b's `refused` rests on it. **For VHL the error line
   cannot say** (review N3). C18 records only that line, and for VHL it is the same for a rejected login and a changed
   page: `no data-schools-payload on the post-login page (login rejected, or the form/page shape changed)`
   (`vhl.rs:509-512`). That VHL serves its login form again rests on one test comment from the Python port
   (`vhl.rs:1118-1119`). So T0 also records, from C18's one wrong-password read, whether VHL's answer to the form post
   held the `user_session` form, and its HTTP status: structure only, no secret, no page kept. `coursework-discover`
   prints only the line, so the main session takes those two facts during that same attempt (if C18 has not yet run,
   then). A form that was absent, or a fact not recorded, is a stop (§12, 15).

### T1. Steps, filling and the reply — `implementer` (Opus 5.5, high) — **CR**

- **Change.** `engine/src/relay/`: the folder and its seven declared files (first commit), then `step.rs`, `fill.rs`
  and `reply.rs` as §6.2 has them. `engine/src/lib.rs`: `pub mod relay;`. The four encoders move out of `zybooks.rs`
  and `vhl.rs` with their tests; those two files, `cloudmodel.rs:304` and `calfeed.rs:993` call the moved ones, so no
  behaviour changes.
- **Files.** `engine/src/relay/{mod,step,fill,reply}.rs` and the three empty siblings; `engine/src/lib.rs`;
  `engine/src/zybooks.rs`, `engine/src/vhl.rs`, `engine/src/cloudmodel.rs`, `engine/src/calfeed.rs` (call sites and
  the comments at `cloudmodel.rs:17` and `calfeed.rs:985` only). None on the list.
- **Test first** (in each file's test module; all pure, no socket):
  - each placeholder form in each of the five positions, with the encoding the design's table gives (design
    `:123-128`); a fourth form, or a placeholder in a header name or a JSON key, is left as text and the step is
    refused;
  - a zyBooks capture can never be filled into a VHL step, and the reverse (design `:133-135`);
  - a password holding CR or LF in a header value is refused, and the refusal does not hold the password;
  - the reply: `Set-Cookie` gone in any letter case; a login page that echoes the username comes back scrubbed
    (design `:162-167`); a `redact` capture is replaced at its pointer, including a token with a character JSON
    escapes; a body with a BOM and no capture comes back byte for byte; one byte over `max_bytes` is `too_large` with
    no body; bytes that are not UTF-8 come back as `body_b64` and decode to the same bytes;
  - a capture filled into a step's URL query, as zyBooks' steps 2 and 3 carry the token (design `:447-448`;
    `zybooks.rs:1095-1105`), answered 200 with no redirect: the `StepResult`'s JSON holds no form of the capture, raw,
    percent-encoded, plus-encoded or JSON-escaped, in `final_url`, in any `redirects[].location` or in any header
    value (C1);
  - a step that takes a capture, whose own reply also holds the captured token in a response header and in a second
    body field: the pointer holds the capture's placeholder, and the `StepResult`'s JSON holds no form of the token
    anywhere else (review N1);
  - a debug print of a filled request holds no secret (the successor of `zybooks.rs:1197`);
  - the four moved tests pass under their old names (`zybooks.rs:1162`, `:1180`, `:1189`; `vhl.rs:1287`).
- **Order with v0.4.7.** T1 does not wait for v0.4.7; whichever lands second is rebased by `integrator` (§3.1).
- **Reviewer.** `reviewer`; `contract-reviewer` on `fill.rs` and `reply.rs`.

### T2. The table's test gains the relay's pins — `contract-engineer` (Opus 5.5, xhigh) — **CR**

- **Change.** `engine/tests/site_table.rs`, two new tests, reading source as text the way the file already does
  (the lane, `:45-48`):
  1. `relay/run.rs` names `url_allowed` in its public entry, and no file under `engine/src/relay/` names another
     check, a host name, or `127.0.0.1` outside a test module (P5). And no file under `engine/src/` outside `relay/`,
     test modules included, names `exec::perform` or any other relay function that takes the check (P5, review N6).
  2. `engine/src/sites.rs` holds no `cfg(test)` outside its own test module.
- **Test first.** It is the test. The first fails until T5 lands; it is committed with T5's branch, not before. The
  second passes today and says so in its commit. So the second pin lands in wave 1 and the first in wave 2 (§7).
- **Files.** `engine/tests/site_table.rs` (on the list).
- **Reviewer.** `contract-reviewer`.

### T3. The kept sign-ins — `implementer` (Opus 5.5, high) — **CR**

- **Change.** `engine/src/relay/session.rs` as §6.2 and design §4 (`:279-318`): per site, the raw `Set-Cookie` lines
  with the address each came from, in order, and the captures a plan marked `persist`, each with its expiry. Never a
  password. `Expires` and `Max-Age` are read off the raw line (ruling R-C5-plan-5, design `:303-311`); expired entries
  are pruned on load and on observe. The record's JSON goes through `ledger::dumps_value` (`CLAUDE.md`, "Engine
  invariants"), then is sealed through `Seal`. `save` and `forget` behave as P22 says, so a run in flight never writes
  back a sign-in the student discarded. `engine/Cargo.toml` gains the one `windows` feature DPAPI needs (F20).
- **Files.** `engine/src/relay/session.rs`, `engine/Cargo.toml`. Neither on the list. **Named and not edited:**
  `engine/src/wincred.rs`, `engine/src/credstore.rs`.
- **Test first.**
  - `Max-Age` wins over `Expires`; an unreadable expiry counts as a session cookie; `Max-Age=0` removes the entry;
  - the report holds, per site, the cookie count, how many are session cookies with no expiry, the earliest expiry
    among the rest, and the names of live captures with their expiries (design `:652`, R4-17), and no value, no cookie
    name and no domain: a unique marker placed in a cookie value and in a capture is absent from the report's JSON;
  - with no folder, a full round of observe and save creates no file anywhere under a temp root;
  - `forget` leaves the site with no kept sign-in and leaves the other site's file byte for byte; on a folder that
    holds none it writes only its marker and is not an error (P22);
  - open, then `forget`, then `save`: afterwards the site has no kept sign-in, both when a record existed before
    `open` and when none did (P22; review I8);
  - Windows only: a saved record read back is the same; the file's bytes do not hold the marker; a file with one byte
    changed is treated as no session, with no panic and one named line;
  - off Windows (`cfg(not(windows))`): with a folder given, nothing is written and the store works in memory.
- **Reviewer.** `reviewer`; `contract-reviewer` on the whole file.

### T4. One step, sent — `implementer` (Opus 5.5, high) — **CR**

- **Change.** `engine/src/relay/exec.rs` as §6.2: the `Sender` trait, the real sender over `ureq` (redirects off in
  the agent; the relay follows up to five itself), and `perform`.
- **Files.** `engine/src/relay/exec.rs`. Not on the list.
- **Test first.**
  - With a store that records reads and a stand-in sender: a step to a host off the row's list answers
    `host_not_allowed` naming the host, **the store saw no read**, and the sender saw no call. The same for `http`, a
    port, userinfo and an IP literal.
  - A redirect to a host off the list stops the chain at that hop with `host_not_allowed`; the hops before it are
    reported; nothing is sent to the new host. A sixth hop is refused.
  - A missing login is `no_credential` and becomes `NoLogin`; a system with no store becomes `NoStore`.
  - The two clocks: each request gets the smaller of what the step and the run have left (design `:189`); a step whose
    time is gone is `timeout` and sends nothing.
  - Through the crate-private entry, with a listener on `127.0.0.1:0`: a cookie set on a redirect is recorded with
    its hop's address; a kept session cookie with no expiry is replayed on the next run's first request; the reply
    the caller gets holds no `Set-Cookie`.
  - A transport error's text never holds the password or a capture (successors of `zybooks.rs:1108`, `:1127`, `:1147`;
    `vhl.rs:1211`).
  - Through the crate-private entry, against the listener: the request that arrives carries the step's own
    `User-Agent` byte for byte, on a `GET` and on a `POST`, and the sender adds no `User-Agent` of its own when a step
    names none (successor of `get_json_sends_a_non_default_user_agent` and `post_json_sends_a_non_default_user_agent`,
    `zybooks.rs:1253`, `:1233`).
- **Reviewer.** `reviewer`; `contract-reviewer` on the order of check, read, fill and send.

### T5. The run on the device — `implementer` (Opus 5.5, high) — **CR**

- **Change.** `engine/src/relay/run.rs` as §6.2: the first call with its `client` block, the batch loop, the budgets,
  the split of a large results post (design `:193`), the 409, and the mapping of the cloud's refusals to `Outcome`.
  Every body the device writes goes through `ledger::dumps_value` (design `:82-83`).
- **Files.** `engine/src/relay/run.rs`; T2's first pin rides this branch. `run.rs` is not on the list.
- **Test first** (a listener on `127.0.0.1:0` stands in for `/relay`; a stand-in `Sender` stands in for the sites):
  - the first call's body holds each offered site's `id`, `hosts`, redacted config and session report, and no
    `credential_target` and no login (the successor of `coursework.rs:4109`);
  - a batch stops at the first failed step and posts what it has (design `:179-180`);
  - each budget ends the run as `Abandoned` with a line that holds one of `FAILURE_MARKERS`
    (`coursework.rs:1758-1770`; design `:197-203`);
  - a 402 is `Unavailable("no entitlement")`, a dead listener is `Unavailable` with today's
    "the service is unavailable" words, a 409 is `Abandoned`; none is an error and none retries inside the slot;
  - a paused site (P9) is absent from `client.sources`;
  - **`a_login_never_leaves_the_device`, the one test that proves it end to end** (C1). A stand-in `Sender` echoes a
    unique username, a unique password and a unique capture marker back in the body, in a response header, in a
    `Location` on a redirect and in the final URL, across a scripted run of several batches that fills all three. The
    capturing step's own reply echoes the capture marker too, in a header, in a second body field, in a `Location`
    and in `final_url`, so the test cannot pass by echoing it only on the steps that fill it (review N1). The
    `127.0.0.1:0` listener standing in for `/relay` keeps every byte it receives over the whole run. Those bytes hold
    no form of any of the three: raw, percent-encoded, plus-encoded or JSON-escaped.
- **Reviewer.** `reviewer`; `contract-reviewer` on the first call's body and on `a_login_never_leaves_the_device`.

### T6. The cloud's per-site functions, and what moves to them — `cloud-engineer` (Opus 5.5, high)

- **Change.** In `cloud/supabase/functions/ingest-coursework/`: the three extracted functions and the rewritten
  `ingestHandler` (§6.3); `sectionMapping`; the two `completions` ports; the two `links` ports if T0 found v0.4.7 on
  `main`. The BOM comment at `parse_zybooks_test.ts:22-23` is corrected (design `:157-160`).
- **Files.** `handler.ts`, `parse_zybooks.ts`, `parse_vhl.ts` and their three test files. **Named and not edited:**
  `engine/tests/fixtures/zybooks-parsed-reference.json`, `vhl-parsed-reference.json` and every other fixture.
- **Test first.**
  - The nine handler tests, the eight zyBooks tests and the five VHL tests pass **unedited** (`handler_test.ts:7-227`,
    `parse_zybooks_test.ts:46-162`, `parse_vhl_test.ts:32-70`). That is the proof `/ingest-coursework` answers the same
    bytes (P20).
  - The parser cases the device had and the cloud did not: §9.2 lists each by name. Each is added here before the
    file that held it is deleted.
  - The ten completion tests, ported (§9.2).
  - The three duration inputs the cloud does not yet assert (§9.3): `2h`, a blank of spaces, and `1H 30M`.
- **Reviewer.** `reviewer`.

### T7a. `/relay`: the function, the table and the gate — `cloud-engineer` (Opus 5.5, high) — **CR**

Wave 1. It needs nothing of T6's: the handler drives whatever job plan `PLANS` names, and its tests inject scripted ones.
- **Change.** The migration (P17); `cloud/supabase/functions/relay/{index,handler,protocol,db}.ts`, with the
  site-plan interface typed in `protocol.ts` (§6.3); `relay/plans/mod.ts` holding only `PLANS` with two job-plan
  stubs; `relay/plans/zybooks.ts` and `relay/plans/vhl.ts` as stubs that retire their site with one `fetch failed`
  warning; `[functions.relay] verify_jwt = false` in `config.toml` (design `:370-373`).
- **Files.** Those, a new `cloud/supabase/migrations/<stamp>_relay.sql`, and their test files. `contract-reviewer`
  reads the migration and its RLS.
- **Test first** (Deno, scripted job plans and scripted results, no network):
  - no bearer is 401 and no membership is 402, each in the house shape, before any row is written;
  - a run row is the caller's own and another account cannot read or advance it;
  - a replayed results post is 409; a row past 15 minutes is swept at the top of the next call;
  - after every scripted step, neither `cursor` nor `parsed` holds a page body, a cookie or a captured value
    (`:426-428`);
  - when a run reaches `done`, its row is deleted, and `parsed` with it (R4-19, design `:654`);
  - the log line for a failure is the error's class and nothing else (`:347-349`).
- **Reviewer.** `reviewer`; `contract-reviewer` on the migration, the gate and the logging.

### T7b. `/relay`: the composite driver — `cloud-engineer` (Opus 5.5, high) — **CR**

Wave 2, after T6 and T7a: the driver calls T6's `ingestZybook`, `ingestVhl` and `finishSource` as each body arrives,
"so there is one copy and not two" (design `:466-482`). It writes no per-site policy of its own; a function it needs
that T6 did not export is a stop, reported to the main session.
- **Change.** `relay/plans/mod.ts`: `SOURCE_PLANS`, `courseworkPlan` and `discoverPlan`, the composite driver of ruling
  R-C5-plan-3 (design `:379-401`), replacing T7a's two job-plan stubs.
- **Files.** `relay/plans/mod.ts`, `relay/plans/mod_test.ts`.
- **Test first** (Deno, scripted site plans and results, no network):
  - round-robin: with two scripted site plans, a full shelf does not starve the short plan and the reverse (design
    `:388-390`);
  - one site's `failed` retires it and the other finishes (`:391-393`); `reauth` re-enters that site's `start` once
    and the second failure is `failed` (`:394-398`);
  - through the real driver, after every step, neither `cursor` nor `parsed` holds a page body, a cookie or a captured
    value;
  - `done`'s `assignments`, `warnings` and `proposals` from a twelve-book shelf spread over several round trips equal
    one `ingestHandler` call on the same bodies (`:482-488`);
  - `plan_version` is the composite string in table order (`zybooks@1+vhl@1`), and it changes when either site plan's
    version does (design `:399-401`);
  - every warning the driver emits for a site that is `failed`, `refused` or retired holds one of `FAILURE_MARKERS`,
    read as text out of `engine/src/coursework.rs` (`:1758-1770`), the way T8a reads `sites.rs` (I3);
  - discovery's `done` carries `outcomes`, one of the three words for each site asked about, beside `zybooks`, `vhl`
    and `errors`; a site plan's `refused` reaches it as `refused`, and a retired site as `failed` (§6.1, review N2).
- **Reviewer.** `reviewer`; `contract-reviewer` on what `cursor` and `parsed` hold.

### T8a. The zyBooks plan — `cloud-engineer` (Opus 5.5, high)

- **Change.** `relay/plans/zybooks.ts`: the three steps of design `:442-452`, the captured token never in a step's
  text, the skip of sign-in when the session report shows a live token, discovery's two steps, and the outcome word
  for P10. Its JSON decode strips a BOM.
- **Files.** `relay/plans/zybooks.ts`, `relay/plans/zybooks_test.ts`.
- **Test first.** Each network test of `zybooks.rs` listed in §9.1, ported: the exact request each step composes
  (method, address, every header, the body, the placeholders) and each failure branch. Plus: every `https://` literal
  in the file has a host that matches a zyBooks pattern read as text from `engine/src/sites.rs`. Plus, for every
  `NotLoggedIn` branch in §9.1, the outcome word P10 gives it: `refused` only for `success: false` at `/v1/signin`,
  `failed` for the rest. Plus: every warning the plan emits for a `failed` or `refused` site holds one of
  `FAILURE_MARKERS`, read as text out of `engine/src/coursework.rs` (I3). Plus: discovery's two steps give the same
  outcome word by the same rule, and it reaches discovery's `outcomes` (§6.1, review N2).
- **Reviewer.** `reviewer`.

### T8b. The VHL plan — `cloud-engineer` (Opus 5.5, high)

- **Change.** `relay/plans/vhl.ts`: the three steps of design `:454-464`; the form step posts **every** named field
  the page's form holds, in order, with the two login fields replaced by placeholders; the dashboard link is read from
  the page, never built; discovery's rows through `sectionMapping`.
- **Files.** `relay/plans/vhl.ts`, `relay/plans/vhl_test.ts`. The pretend login and landing pages are built in the
  test file, as `vhl.rs`'s tests build them; no new fixture.
- **Test first.** Each login-flow test of `vhl.rs` listed in §9.1, ported. Plus the same host check as T8a against
  VHL's patterns, and: a dashboard link on a host off the list is reported by the device as `host_not_allowed` and the
  plan turns that into one named warning that holds a marker, for example
  `vhl: fetch failed (the dashboard is on a host Knowlu may not use); nothing changed`, with the outcome `failed` and
  no retry. Plus, for every `NotLoggedIn` branch in §9.1, the outcome word P10 gives it: `refused` only when the
  answer to the form post is the login form again, `failed` for the rest. Plus: every warning the plan emits for a
  `failed` or `refused` site holds one of `FAILURE_MARKERS`, read as text out of `engine/src/coursework.rs` (I3).
  Plus: discovery's steps give the same outcome word by the same rule, and it reaches discovery's `outcomes` (§6.1,
  review N2).
- **Dispatch rule.** Not dispatched until T0 item 8 has recorded what VHL's answer to a wrong password holds. If that
  answer held no `user_session` form, `refused` above is redefined to the page that was seen first (§12, 15; review
  N3).
- **Reviewer.** `reviewer`.

### S1. Staging gets the function — the main session

After T7a, T7b, T8a and T8b pass review: the migration with `supabase db push --include-all` and the function deploy, on
**staging only**. Then one read: the table exists, is empty, and its RLS is on. No subagent does this.

### S2. The platform's real ceiling — the main session

The design's 16 MiB results post is to be measured on staging, not assumed (design `:193`). One post of that size to
the staging function. If the platform refuses below it, the per-response cap drops to 1 MiB as the design says, in one
commit to `relay/protocol.ts` and `relay/run.rs` by their builders, before T12.

### T9a to T9d: `coursework` drives the relay

Four tasks, in this order, all on `engine/src/coursework.rs`, each with its own review, so that the one judgment that
matters most (what `done` is trusted for, T9c) is a diff of its own. Each merges into the lane, never to `main` alone;
the lane reaches `main` only through T15. Common to all four: none edits the contract list. **Named and not edited:**
`engine/src/write.rs`, `journal.rs`, `ledger.rs`, `entitle.rs`, `engine/tests/entitlement_gate.rs` (it must pass
unedited, `:314-359`), `engine/tests/surface_oracle.rs`, `app/src/account.rs`, `app/src/credentials.rs`.

### T9a. The account path drives the relay — `implementer` (Opus 5.5, high) — **CR**

- **Change.**
  - The account path (`collect_cloud`, `coursework.rs:1052-1119`, and its v0.4.4 form) no longer fetches. It builds the
    offer (each enabled site row with a login), calls `relay::run::run`, and on `Done` decodes the reply with
    `decode_coursework_reply`. Completions come from `done.completions` and go where the sink's figures go today
    (`coursework.rs:1943-1962`), with no check yet: T9c adds it before anything leaves the lane. Links are not read
    until T9c.
  - `Unavailable` and `Abandoned` are one warning each and nothing is written (design `:207-213`). Each line holds a
    marker (I3): `coursework: the service is unavailable (<label>); nothing changed` and
    `coursework: fetch failed (<reason>); nothing changed`.
  - The test seam (P13): the function that takes injected fetchers takes an injected relay answer instead, and the
    stand-in records the `client` it was handed. The local path (`collect`) is **not** removed here; it stays
    reachable for a vault with no account until T12.
  - No behaviour change in what is written: from the same rows, the same notes, journal and run record.
- **Files.** `engine/src/coursework.rs`, `engine/tests/coursework_names.rs` (v0.4.4's pin: its injected fetchers become
  an injected answer).
- **Test first.**
  - With an injected answer: the notes written are byte for byte what today's account path writes from the same rows
    (the existing reply tests, re-pointed: `coursework.rs:4167`, `:4189`).
  - The tests of §9.3 marked "re-pointed in T9a", their assertions unchanged, including the ones that act on a
    completion figure, now fed from `done.completions`.
  - `Unavailable` and `Abandoned` each write one line that holds one of `FAILURE_MARKERS`, and nothing else changes.
  - A dry run reaches the relay and leaves the vault's bytes unchanged (old plan `:3985-3993`).
  - The run record's steps and counts are unchanged (`coursework.rs:3610`; v0.4.4's `coursework_names.rs`).
- **Reviewer.** `reviewer`; `contract-reviewer` on the decode and on what reaches `sync_coursework`.

### T9b. The outcomes and the pause — `implementer` (Opus 5.5, high) — **CR**

Built to question 2's recommendation, "pause" (P9). A different answer after T9b has started is a stop (§12, 13).
- **Change.**
  - Each site is reduced to one `RowOutcome` (P8): `NoLogin` and `NoStore` from what the device saw itself; `Read`,
    `Refused` and `Failed` from `done.outcomes`, where `refused` means only what P10 defines. Then
    `sites::apply_login_signal` is called once per site, as v0.4.4's path does. A dry run raises and clears nothing.
  - An offered site with no entry in `done.outcomes`, or with a word other than the three, is `Failed`, with one
    warning that holds one of `FAILURE_MARKERS`, for example
    `<id>: fetch failed (the service sent no outcome for this site); nothing changed` (review N4). A cloud typo never
    pauses a site.
  - The pause (P9): a site whose `login:<id>:<device>` item is open on this computer is left out of the offer, and the
    run writes the paused line of P9, which holds `session invalid`.
- **Files.** `engine/src/coursework.rs`.
- **Test first.**
  - `outcomes` of `refused` raises one `login:<id>:<device>` item; a second run raises no second; the next run does not
    offer that site and prints the paused line; the other site still runs (the old plan's three cases, old plan
    `:3925-3972`, in v0.4.4's terms).
  - The paused line holds one of `FAILURE_MARKERS`, and `rank_warnings` ranks it above a benign per-item note (I3).
  - `outcomes` of `failed` raises no item and pauses nothing: the next run offers the site again.
  - `outcomes` with no entry for an offered site, and `outcomes` with an unknown word such as `refuse`: each is
    `Failed`, raises no item, pauses nothing, and writes one line that holds a marker (N4).
  - Another computer's open item does not pause this one.
- **Reviewer.** `reviewer`; `contract-reviewer` on the outcome mapping.

### T9c. What `done` is trusted for — `implementer` (Opus 5.5, high) — **CR**

- **Change.**
  - Completions: P10's check before a figure is used. A figure that fails is dropped and named.
  - Links, if v0.4.7 is on `main`: from `done.links` after P11's check, going where v0.4.7's map goes (v0.4.7 plan
    `:636-643`). The check calls v0.4.7's own form check in `engine/src/links.rs` and edits nothing there.
  - **The slug guard** (review I6). Today nothing on the device refuses a reply row's slug: `assignment_from_row` takes
    it as sent (`coursework.rs:888-906`, `:893`), the note path is `tasks_dir.join(format!("{}.md", item.slug))`
    (`:588`; the archive's join at `:542`), and `write::create` checks only that the path is inside the vault
    (`write.rs:472`, `ids::inside_vault` at `ids.rs:255-267`). So a row whose slug is `../approvals/x` would write
    `approvals/x.md`, inside the vault and outside `tasks/`. `assignment_from_row` refuses a slug that is empty or
    holds `/`, `\` or `..`, and the row is dropped with one named warning. This also guards today's
    `/ingest-coursework` path.
- **Files.** `engine/src/coursework.rs`. **Named and not edited:** `engine/src/links.rs` (on the contract list from
  v0.4.7; a needed change there is a stop, §12, 3).
- **Test first.**
  - A figure with another site's uid prefix, a negative or non-finite number, or a site the run did not ask about is
    dropped and named; a good one marks the note done exactly as today (successors of `coursework.rs:4707-4786`).
  - A link to another host, or one that fails v0.4.7's form check, is dropped (only if v0.4.7 is on `main`).
  - A reply row whose slug is empty, or holds `/`, `\` or `..`, writes nothing anywhere and names one warning. It
    fails today.
- **Reviewer.** `reviewer`; `contract-reviewer` on what `done` is trusted for.

### T9d. `--session-dir` — `implementer` (Opus 5.5, medium)

- **Change.** `--session-dir` on `coursework` (`main.rs:115`), handed to `relay::run::run`. `slot_argv` gains a
  parameter for the profile's data folder, since today it takes none (`scheduler.rs:520`), and builds
  `<data_dir>/sessions` itself, so the value is `slot_argv`'s to test and not its caller's (review N7). Its one caller in
  `scheduler.rs` passes `cs.data_dir`, which is in scope there (`scheduler.rs:973`, the call at `:989`). Only the
  `coursework` step carries the flag.
- **Files.** `engine/src/coursework.rs`, `engine/src/main.rs`, `app/src/scheduler.rs`, `app/tests/scheduler.rs` (its
  twelve `slot_argv` calls gain the new argument), `app/tests/account.rs` (one test).
- **Test first.**
  - With `--session-dir`, a run that set a cookie leaves `<dir>/<id>.bin`; without it, nothing is written
    (old plan `:3995-4003`).
  - `slot_argv`'s `coursework` step carries the flag, and its value is exactly `<data_dir>/sessions` for the data
    folder given and is not under the vault, with the vault and the data folder in two separate temp folders; no other
    step carries it (review N7: the kept zyBooks token is password-equivalent, C5-D5, and never belongs in the vault,
    C5-D4).
  - F29, in `app/tests/account.rs` beside `delete_local_data_never_climbs_out_of_the_backups_root` (`:1061`): a
    `sessions` folder made where `slot_argv` points is gone after `delete_local_data`. It passes an empty session
    target, so `credentials::delete` is never reached (`app/src/account.rs:1741-1743`) and the test needs no
    `CREDMAN_LOCK`, as its neighbour says of itself (`app/tests/account.rs:1077-1078`).
- **Reviewer.** `reviewer`. Not **CR**: it adds a flag and a path; what is written there is T3's, which is.

### T10. Discovery over the relay, and the way out of the pause — `implementer` (Opus 5.5, high) — **CR**

- **Change.**
  - `discover_json` (`coursework.rs:1602-1674`, and its v0.4.4 form) runs the `coursework-discover` job through
    `relay::run::run` and prints `done` as it comes. The three flags of P14 on the command (`main.rs:131-145`).
  - `app/src/onboarding.rs` `discovery_argv` (`:74-85`) adds the three flags, from the app's own constants and the
    pending session's target name (`account.rs:32`). A name, never a secret (design `:492-495`).
  - `app/src/sources.rs`: the check after a save passes `--vault`. `sites::clear_own_login_item` is added (§6.2), and
    `source_sign_in` and `add_source` call it after a save, unless the check was refused by the site (P9). "Refused"
    is read only from the printed `outcomes` field (§6.1, review N2): that site's entry is `refused`. Never from the
    `errors` text, which the cloud now words. An absent `outcomes`, or an absent or unknown entry, counts as `failed`
    (T9b's rule, N4), so the save clears.
  - The same two commands call `relay::session::forget(<data_dir>/sessions, id)` after the login is saved and before
    the check runs (P22). The check is given no `--session-dir`. A slot already running cannot write the old sign-in
    back: T3's `save` refuses a record that changed since `open` (P22).
- **Files.** `engine/src/coursework.rs`, `engine/src/main.rs`, `engine/src/sites.rs`, `app/src/onboarding.rs`,
  `app/src/sources.rs`, `app/tests/sources.rs`, `app/tests/onboarding.rs`. None on the list. **Named and not edited:**
  `app/src/credentials.rs`, `app/src/account.rs`, `app/src/commands.rs`, `app/src/main.rs`.
- **Test first.**
  - Discovery with no client prints one `errors` line per site asked about and exits 0; with no target and no vault
    it prints today's empty shape (`coursework.rs:3938`).
  - With an injected answer, the printed object is the answer, through `ledger::dumps_value`.
  - `discovery_argv` holds the three flags and no secret; the session target is a name.
  - A save whose check's `outcomes` says `read` clears this computer's item and no other computer's; one whose
    `outcomes` says `refused` leaves it; one whose check could not run (no network, so no `outcomes`) clears it; one
    whose `errors` line reads like a rejection but whose `outcomes` says `failed` clears it, because the text is never
    read (N2). Each with a fake store.
  - The journal shows the clear as the student's, not an agent's.
  - A save for one site removes that site's kept sign-in file and leaves the other site's; the check's argv holds no
    `--session-dir` (P22).
- **Dispatch rule.** Not dispatched until T0's U1 is read. If the wizard has no live membership at its logins panel,
  this task stops and the question goes to Quinn (§12).
- **Reviewer.** `reviewer`; `contract-reviewer` on `sources.rs`.

### T11. The tripwires for the deletion — `test-writer` (Opus 5.5, high)

- **Change.** Tests only, written to fail until T12.
  1. `engine/tests/dependency_boundary.rs`: `the_engine_holds_no_portal_url_and_no_login_flow`, the old plan's test
     (old plan `:4312-4342`) with P21's allowed files, and with two changes to its scan. The old one reads one folder,
     `read_dir(&src)` (old plan `:4323`); this one walks `engine/src/` recursively, so `engine/src/relay/` and
     `engine/src/mailreconcile/` are read. And it splits each file at its test module and reads only the part before,
     so a test's own pretend page, such as `coursework.rs:4793`'s `js-student-dashboard-app`, is not a finding. It
     also pins that `ureq` keeps `cookies` and gains no `json` feature, and that `cookie_store` is not a direct
     dependency (design `:303-311`, `:538-541`).
  2. `engine/src/mailreconcile/rules.rs`, test module only: the tripwire of P16, reading the two cloud parsers, with the
     needle changed to the TypeScript form (P16).
- **Files.** Those two. Neither is on the list.
- **Reviewer.** `reviewer`.

### T13. The table's test after the readers — `contract-engineer` (Opus 5.5, xhigh) — **CR**

Written before T12 on the same branch; it fails to compile until T12's commit, and the report shows that.
- **Change.** `engine/tests/site_table.rs`: §9.4, test by test. The `include_str!` of the two reader files goes.
- **Files.** `engine/tests/site_table.rs` (on the list).
- **Reviewer.** `contract-reviewer`.

### T12. The readers leave — `implementer` (Opus 5.5, high) — **CR**

Not merged before question 6 is answered (§5.2).
- **Change.** §9, exactly: the two files deleted; the local path, the fetchers, the row shapers, the request builder
  and the POST wrapper out of `coursework.rs`; `Reader` out of `sites.rs`; the two `pub mod` lines out of `lib.rs`; the
  `ureq` comment in `engine/Cargo.toml:47-50` rewritten to name the relay. The no-account line of P12.
- **Files.** Deleted: `engine/src/zybooks.rs`, `engine/src/vhl.rs`. Edited: `engine/src/coursework.rs`,
  `engine/src/sites.rs`, `engine/src/lib.rs`, `engine/Cargo.toml`, `app/src/scaffold.rs:288` and
  `app/tests/scaffold.rs:782` (comments that name the device parsers), and, in
  `cloud/supabase/functions/ingest-coursework/`, the comments that name the deleted files or the device's own login
  flow: `pyshims.ts:4` (`zybooks::round2`), `parse_zybooks.ts:1` (`engine/src/zybooks.rs`), `parse_vhl.ts:2`
  (`engine/src/vhl.rs` and `coursework::parse_duration_hours`), `parse_vhl.ts:5-7` (the device "does the whole
  credentialed half … and posts the page here") and `parse_zybooks_test.ts:9` (it says the Rust byte-for-byte test
  "stays where it is", §9.2). Comments only; T6's edits in the same files are on other lines. None on the list.
- **Test first.** T11's two tests and T13's file fail before and pass after. `coursework` on a vault that resolves no
  cloud client prints P12's line, exits 0 and leaves the vault's bytes unchanged. The report gives the test count
  before and after, counted at the branch point: it falls by the tests in the two files (44 and 40 today, §9) less
  those T1 moved, and the report matches every fallen test to its successor in §9.
- **Reviewer.** `reviewer`; `contract-reviewer` on the whole diff.

### T14. The reference docs — `docs-keeper` (Sonnet 5.5, high)

- `docs/reference/engine-commands.md`: `coursework` (`:55`, which says where passwords come from), the relay, the
  paused line, `--session-dir`; `coursework-discover` and its three flags (`:81`).
- `docs/reference/app.md`: the sessions folder under the profile's data, and that `slot_argv` passes it.
- `docs/reference/toolchain.md:21-23`: the `cookies` note names `vhl::default_opener`, which is gone; it names the
  relay's sender instead.
- `cloud/supabase/README.md`: the `relay` function, `relay_runs`, and how a site plan is repaired by a deploy.
- `HANDOFF.md`: the relay's state; the Launch block's relay item (`:587-590`) marked as moved, by ruling 30.
- `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`: one new section, "The relay", holding §15's ten items as
  written here, with Quinn's answers to questions 6 and 7 once given. Nothing already in that note is reworded.
- **Not edited:** `CLAUDE.md` and `VISION.md`. The lines that go stale are listed in §14 for Quinn.
- **Reviewer.** `reviewer`.

### T15. The merge train — `integrator` (Opus 5.5, high)

Rebases the lane on `main`, re-runs both gates and the Deno suite, and asks for the whole-branch review: `reviewer` on
everything, `contract-reviewer` on every **CR** diff together. Then the main session runs §11.

---

## 9. What is deleted, and what replaces each test

The rule, from the old plan and kept (old plan `:1103-1107`): **a test is ported before the file that holds it is
deleted.** T6, T8a and T8b come before T12 for that reason. T12's report matches every test that falls to its line
here.

Counts are of `fn name() {` lines inside each test module, taken today: 44 in `zybooks.rs`, 40 in `vhl.rs`. T12
recounts at its branch point (v0.4.4 and v0.4.7 each add a few).

### 9.1 `engine/src/zybooks.rs` and `engine/src/vhl.rs`: the sign-in and fetch tests

Both files are deleted whole. The frozen `zybooks-parsed-reference.json` and `vhl-parsed-reference.json` are **not
touched and not regenerated**; they stay the cloud parsers' oracles (design `:519-521`).

| Test today | Line | Its coverage goes to |
|---|---|---|
| **zyBooks** | | |
| `get_json_percent_encodes_the_token_into_the_query` | `zybooks.rs:1095` | T1 (a capture in a URL is percent-encoded); T8a (step 2's exact address) |
| `no_error_escaping_get_json_carries_the_token` | `:1108` | T4 (a transport error holds no capture) |
| `a_malformed_url_does_not_leak_the_token_either` | `:1127` | T4 (a bad address is `bad_step`, its detail scrubbed) |
| `no_error_escaping_post_json_carries_the_password` | `:1147` | T4 |
| `scrub_replaces_the_raw_percent_encoded_and_json_escaped_forms` | `:1162` | **Moved** by T1, same name |
| `quote_matches_python_urllib_quote_with_no_safe_characters` | `:1180` | **Moved** by T1 |
| `json_escape_matches_pythons_ensure_ascii_dumps` | `:1189` | **Moved** by T1 |
| `a_debug_print_of_a_request_hides_the_token_and_the_body` | `:1197` | T1 (`Filled`'s debug print) |
| `get_json_decodes_a_bom_prefixed_response` | `:1216` | T1 (the BOM travels untouched); T8a (the plan's decode strips it) |
| `post_json_sends_a_non_default_user_agent`, `get_json_sends_a_non_default_user_agent` | `:1233`, `:1253` | T8a (every step carries the header); T4 (the sender sends the step's header and adds none of its own) |
| `the_user_agent_is_an_honest_identifying_string` | `:1262` | T8a (question 8 decides the words on a Mac) |
| `get_json_appends_with_an_ampersand_when_the_url_already_has_a_query` | `:1269` | T8a (step 2's and step 3's exact addresses) |
| `signin_rejects_a_failed_login_without_naming_the_password` | `:1278` | T8a (`success: false` at sign-in is the outcome `refused`); T1 (the scrub) |
| `signin_returns_the_token_and_user_id` | `:1292` | T8a; T1 (the capture is kept and redacted) |
| `fetch_zybook_codes_reads_the_nested_item_list` | `:1306` | T8a |
| `a_dead_session_on_the_item_list_is_not_an_empty_shelf` | `:1317` | T8a (sign in again once, then `failed`) |
| `a_dead_session_on_an_assignment_fetch_names_the_book` | `:1330` | T6 (`ingestZybook` checks `requireSuccess` first); T8a (the outcome `failed`) |
| **VHL** | | |
| `discover_sections_finds_every_course_and_section_once`, `discover_sections_is_first_seen_order` | `vhl.rs:673`, `:683` | T8b (discovery's rows) |
| `login_and_fetch_dashboard_happy_path` | `:1053` | T8b (the three steps, in order) |
| `login_post_body_carries_lt_and_service_from_the_parsed_form` | `:1082` | T8b |
| `login_rejected_serves_login_page_again_raises_not_logged_in` | `:1117` | T8b (the outcome `refused`) |
| `payload_with_no_open_enrollment_raises_not_logged_in`, `open_enrollment_without_dashboard_link_raises_not_logged_in` | `:1133`, `:1146` | T8b (the outcome `failed`, P10: no pause) |
| `the_three_failure_modes_report_distinct_messages` | `:1160` | T8b (three distinct lines; the login form again is `refused`, the other two `failed`) |
| `no_user_session_form_raises_not_logged_in`, `form_without_authenticity_token_raises_not_logged_in` | `:1183`, `:1194` | T8b (the outcome `failed`) |
| `a_transport_failure_never_carries_the_password` | `:1211` | T4 |
| `every_named_field_in_the_form_is_scraped_not_a_fixed_list` | `:1240` | T8b |
| `a_single_quoted_attribute_value_in_the_form_is_read`, `an_escaped_attribute_value_is_unescaped_before_it_is_posted`, `a_button_with_an_explicit_value_keeps_it` | `:1267`, `:1278`, `:1301` | T8b; T1 (the form position's encoding) |
| `urlencode_uses_quote_plus_exactly_as_urllib_does` | `:1287` | **Moved** by T1 |
| `the_user_agent_is_an_honest_identifying_string` | `:1311` | T8b |

### 9.2 The same two files: the parser and completion tests

The cloud parsers already exist and are held to the frozen references. The device kept a second copy of the parsers
with a larger test suite. Each device case below needs a cloud case before T12. "Reference" means the cloud's
all-fields test against the frozen file (`parse_zybooks_test.ts:46`, `parse_vhl_test.ts:32`); T6 confirms, field by
field, that the test really compares the field, and adds a case where it does not.

| Test today | Line | Cloud case |
|---|---|---|
| **zyBooks** | | |
| `parses_every_assignment_in_the_real_payload`, `uid_and_slug_shape`, `title_is_prefixed_with_the_course_label`, `body_lists_points_and_section_count`, `the_parsed_payload_matches_python_byte_for_byte` | `zybooks.rs:831`, `:846`, `:856`, `:889`, `:909` | Reference. The byte-for-byte test has no byte-for-byte successor (below) |
| `utc_due_date_converts_to_central_2359` | `:838` | exists, `parse_zybooks_test.ts:55` |
| `assignment_without_a_due_date_is_skipped_with_a_warning` | `:944` | exists, `:81` |
| `invisible_assignment_is_skipped`, `a_missing_visible_flag_leaves_the_assignment_visible` | `:956`, `:965` | exists, `:117` |
| `falsy_success_payload_raises_not_logged_in` | `:1005` | exists, `:64` |
| `multiple_due_dates_takes_the_earliest_and_warns` | `:1032` | exists, `:95` |
| `effort_scales_with_section_count`, `lab_effort_hits_the_category_floor`, `importance_comes_from_the_category_table`, `unknown_category_falls_back_to_default_importance_and_warns`, `category_of_matches_prefix_case_insensitively`, `payload_without_a_success_key_is_still_parsed`, `an_unreadable_due_date_skips_the_item_rather_than_the_source`, `a_seconds_less_stamp_is_not_a_due_date` | `:862`, `:871`, `:883`, `:978`, `:997`, `:1022`, `:1069`, `:1083` | **T6 adds each**, unless T6 shows an existing case asserts it |
| `course_slug_from_config_cannot_carry_a_path_separator` | `:1050` | **T6 adds it. And T9c adds the device's guard and its test** (review I6): a reply row whose slug is empty or holds `/`, `\` or `..` writes nothing. The device parsers clean such a slug only on the local path; on today's account path the slug is the server's and nothing on the device checks it (`coursework.rs:893`, `:588`; `write.rs:472`) |
| The six completion tests | `:1363-1416` | **T6 ports each**, same names in the cloud's style |
| **VHL** | | |
| `parses_every_bucket_in_the_real_dashboard`, `bucket_due_is_2359_local`, `uid_carries_section_and_date`, `slug_is_stable_per_date`, `title_names_the_day_and_the_count`, `the_parsed_dashboard_matches_python_byte_for_byte` | `vhl.rs:803`, `:810`, `:819`, `:825`, `:834`, `:879` | Reference. The byte-for-byte test has no byte-for-byte successor (below) |
| `effort_comes_from_vhls_own_estimate`, `partially_complete_bucket_grosses_the_estimate_up`, `unparseable_estimate_is_skipped_with_a_warning` | `:843`, `:852`, `:1003` | exist, `parse_vhl_test.ts:60`, `:70` |
| `login_page_raises_not_logged_in` | `:914` | exists, `:44` |
| `unknown_section_is_skipped_with_a_warning` | `:989` | exists, `:52` |
| `not_logged_in_is_the_shared_cross_source_class` | `:971` | exists, `handler_test.ts:57` (a dead session is one named warning for either site) |
| `importance_comes_from_config`, `missing_attribute_raises_not_logged_in`, `invalid_json_in_attribute_raises_not_logged_in`, `summaries_object_instead_of_list_raises_not_logged_in`, `summaries_scalar_instead_of_list_raises_not_logged_in`, `single_quoted_summaries_attribute_is_accepted` | `:864`, `:928`, `:938`, `:949`, `:961`, `:1017` | **T6 adds each**, unless an existing case asserts it |
| `course_slug_from_config_cannot_carry_a_path_separator` | `:1035` | **T6 adds it**; the device test above covers both sites |
| The four completion tests | `:1351-1386` | **T6 ports each** |

If v0.4.7 is on `main`, its link tests in the two files (v0.4.7 plan `:597-604`) are ported by T6 the same way, and the
host and form cases stay on the device with the check (P11).

**After T12, nothing compares the two frozen references byte for byte.** The two Rust tests that do
(`zybooks.rs:909`, `vhl.rs:879`) go with their files. The cloud's comparison is structural by design: JavaScript writes
`1.0` as `1`, so a byte comparison would fail a correct port on the first whole-number `effort_hours`
(`parse_zybooks_test.ts:5-9`). That comment says the rows "still pin every field and its order, which is the property
the reference was frozen for", and that the Rust byte test "stays where it is"; T12 corrects the second part.
*Decided:* no byte-for-byte test is ported, and the frozen files are untouched and stay the cloud parsers' oracles.
*Why:* after the relay, the parsed rows are an answer on the wire, not bytes the device writes. The bytes a vault holds
are written by the device from decoded rows, through the same write path as today, and T9a's re-pointed reply tests
hold them. *What is lost:* a check that a parser's own output, serialised, is Python's bytes. Nothing reads those bytes
after T12. §14.2 lists this beside rule 2's sentence for Quinn.

### 9.3 `engine/src/coursework.rs`

**What goes** (today's lines; v0.4.4 and v0.4.7 will have moved them, so T12 finds each by name):
`Fetcher` (`:664`), `BookRouting` (`:681`), `route_zybook` (`:692`), `fetch_zybooks` (`:701`), `fetch_zybooks_into`
(`:711-750`), `absorb_zybooks_book` (`:755`), `fetch_vhl` (`:777`), `fetch_vhl_into` (`:786-805`), the off-Windows
stubs if v0.4.4 has not already removed them (`:810-832`), `FetchedSource` (`:912`), `CompletionSink` and
`completions_from_sources` (`:919-940`), `coursework_request` (`:945`), the POST half of `post_coursework`
(`:976-1022`), `zybooks_rows` (`:1544`), `vhl_rows` (`:1572`), `collect` (`:1696-1753`), `parse_duration_hours` (`:103`)
with its pattern, the fetcher argument of `main_with_fetchers` (`:1831`), and v0.4.4's `reader_rows`, `base_refused`
and `fetch_for_request` (the lane, `coursework.rs:679`, `:713`, `:1156`). VHL's `base_url` is no longer read: the
address is the plan's (design `:543-545`). The key stays in existing vaults' files, unread.

**What stays:** the list of F10, `redact`, `yaml_to_json_for_request`, `assignment_from_row`, the decoder (P13),
`write_mapping`, and v0.4.4's `add_source_block`.

| Tests today | Line | What happens |
|---|---|---|
| The request's shape: `the_coursework_payload_carries_no_credential` and its loopback harness; v0.4.4's pin that `coursework_request` names both sites | `:4109`, `:4047-4092`; v0.4.4 plan `:318-319` | **Go.** T5's first-call test covers them: the body names each site and holds no login and no target |
| The reply's decoding: `post_coursework_keeps_the_good_row_and_warns_on_the_malformed_one` | `:4189` | **Stays**, calling `decode_coursework_reply` with no socket |
| `a_dead_service_is_one_named_warning_and_nothing_changes` | `:4167` | **Re-pointed** in T9a: the relay answers `Unavailable` |
| `a_bad_timezone_still_resolves_locally_and_the_request_carries_the_fallback` | `:4229` | **Re-pointed** in T9a. Its first half, `resolve_timezone`'s one warning and fallback (`:4232-4238`), is unchanged. Its second half calls `coursework_request` (`:4239`), which T12 deletes; it asserts instead that the `client.timezone` the account path hands the relay is `DEFAULT_TZ`, read from the stand-in that records the `client` (T9a) |
| `parse_duration_hours_and_minutes`, `parse_duration_minutes_only`, `parse_duration_single_digit_minutes`, `parse_duration_hours_only`, `parse_duration_rejects_garbage`, `parse_duration_rejects_empty`, `the_case_of_the_unit_letters_does_not_matter` | `:3865-3900` | **Go** with `parse_duration_hours` (T12). The cloud's counterpart is `parse_vhl_test.ts:60`, which asserts `1h 22m`, `27m`, `3h 4m`, the empty string and `about an hour`. T6 adds the three inputs it lacks: `2h`, a blank of spaces, and `1H 30M`. They pass on today's cloud parser (`parse_vhl.ts:15` trims and ignores case), so T6's commit says they pin what already holds |
| The local path through injected fetchers: `disabled_sources_fetch_nothing` to `a_configured_ignore_is_silent_but_a_new_code_is_not` | `:3156-3396` | Each is one of three kinds. *What a disabled or paused site does:* re-pointed in T9a (a disabled site is not offered); T9b adds the paused case. *Routing, ignoring and mapping a book or a section:* **go**; the cloud holds those rules and tests them (`handler_test.ts:98`, `:127`, `:155`; `parse_zybooks_test.ts:153`, `:162`). *What the run writes from good rows:* re-pointed in T9a with an injected answer |
| `main_returns_zero_even_when_everything_fails`, `runner_log_surfaces_the_session_failure_over_a_benign_warning`, `main_journals_under_the_runners_via_and_run_id`, `main_writes_a_coursework_run_record_with_per_source_counts` | `:3483`, `:3524`, `:3560`, `:3610` | **Stay**, re-pointed in T9a at an injected answer. Their assertions do not change |
| `discover_json_with_no_vault_and_no_targets_is_the_empty_shape` | `:3938` | **Stays** |
| `zybooks_rows_routes_each_code_the_way_fetch_zybooks_does`, `vhl_rows_are_mapped_the_way_parse_dashboard_routes_a_section` | `:3944`, `:3972` | **Go.** T8a's and T8b's discovery tests cover them, through the one shared predicate each (`routeZybook`, `sectionMapping`) |
| The completion tests that read raw pages on the device, `the_cloud_path_reads_completion_from_the_raw_payloads_it_posts` among them | `:4707-4786` | The ones that read a page **go**, to T6's ports. The ones that act on a figure **stay**, re-pointed in T9a at `done.completions`; T9c adds the checks |
| v0.4.4's `base_url` tests, and its test of a 307 answered to VHL's sign-in | v0.4.4 plan `:414-422`, `:477-478` | **Go.** T4's off-list and redirect tests cover them for every address, not one |
| v0.4.4's sign-in signal tests | v0.4.4 plan `:520-534` | **Stay.** The account-path one is re-pointed in T9b at an injected answer; "one function raises and clears" is unchanged |

`coursework.rs`'s test module is large, and this table names the tests by group where it could not name each one. So
the reports of T9a to T9d and of T12 each carry the full list: every test removed or re-pointed, with its row here. A removed test
with no row is a stop (§12).

### 9.4 `engine/tests/site_table.rs` (T13, `contract-engineer`)

| Test (the v0.4.4 lane, unmerged) | Line | What happens |
|---|---|---|
| `the_rows_with_a_login_are_exactly_these_with_these_hosts_and_labels` | `:80` | Stays. It is now also the list of sites the relay may sign in to |
| The five grammar, matching, one-address and id tests | `:96`, `:128`, `:156`, `:207`, `:232` | Stay |
| `the_rows_with_a_reader_are_exactly_zybooks_and_vhl` | `:248` | **Goes** with `Reader` (P15). In its place: every row with a `login` has a plan file named for its `id` under `cloud/supabase/functions/relay/plans/`, and every plan file there is such a row |
| `each_reader_rows_id_is_its_parsers_created_by_and_uid_prefix` | `:258` | **Re-pointed** at the cloud parsers' text (`parse_zybooks.ts:182`, `:195`; `parse_vhl.ts:133`, `:146`) |
| `every_host_the_readers_call_in_code_is_allowed_by_its_row` | `:282` | **Goes.** Three things cover it: T11's scan (the device names no host outside the table), T8a's and T8b's host checks on the plans, and T4's test that every request and hop is checked |
| `every_site_the_wizard_offers_is_a_row_with_a_login` | `:309` | Stays |
| T2's two pins | new | Stay |

### 9.5 Other readers of the deleted files

- `engine/src/mailreconcile/rules.rs:1426-1449`: re-pointed (P16, T11).
- `engine/src/cloudmodel.rs:304` and `engine/src/calfeed.rs:993`: both call the moved `scrub` from T1 on. The
  calendar feed's error scrub is not the relay's business, but it borrows the same function, so it must keep
  compiling when the reader file goes.
- `engine/src/lib.rs`: the two `pub mod` lines go in T12's commit, since a declared file that is gone is a hard error.
- Comments only: `app/src/scaffold.rs:288`, `app/tests/scaffold.rs:782`, `engine/Cargo.toml:9-13` (the header names
  the `coursework<->vhl` and `coursework<->zybooks` cycles, which end), and in `ingest-coursework/`: `pyshims.ts:4`,
  `parse_zybooks.ts:1`, `parse_vhl.ts:2` and `:5-7`, and `parse_zybooks_test.ts:9`, which names
  `zybooks::tests::the_parsed_payload_matches_python_byte_for_byte` (§9.2). All are T12's.
- `engine/tests/no_console.rs`: neither deleted file starts a child process as the old plan read it (old plan
  `:4395-4401`); T12 checks again and edits nothing there.

---

## 10. Fidelity ledger

From each design decision and ruling to the task that builds it and the test that proves it. "Changed" names the
decision in §2 that changes how it is built, never what it promises.

| Design | What it says | Task | The test that proves it | Changed by |
|---|---|---|---|---|
| C5-D1 (`:49`) | One endpoint, a batch at a time; the device composes no request | T5, T7a, T7b | T5's first-call and batch tests; T7a's protocol tests; T11's scan | — |
| C5-D2 (`:50`) | The host table is in the engine and the app imports it | (v0.4.4), T2 | `site_table.rs:80`; T2's pins | P2, P4 |
| C5-D3 (`:51`) | Every request and every hop is checked, placeholder or not | T4 | T4's off-list, redirect and "no login read" tests | P3, P5 |
| C5-D4 (`:52`) | Kept sign-ins on the device, sealed, never in the vault | T3, T9d | T3's tests; T9d's `--session-dir` test | §4 (off Windows) |
| C5-D5 (`:53`) | A captured value stays on the device and is redacted from what goes back | T1, T3, T5 | T1's capture, pointer and URL-scrub tests; **T5's `a_login_never_leaves_the_device`** (C1); T3's marker test | — |
| C5-D6 (`:54`) | `Set-Cookie` is stripped; the cloud never sees a cookie | T1, T4, T7a, T7b | T1's strip test; T4's loopback test; T7a's and T7b's cursor and parsed shape tests | — |
| C5-D7 (`:55`) | No new engine command | T9d, T10 | `engine/src/main.rs` gains flags only; T14's reference lists no `relay` command | P19 |
| C5-D8 (`:56`) | Versioned plan modules; a run row that holds no page and no secret | T7a, T7b, T8a, T8b | T7a's and T7b's shape tests after every step; T7b's `plan_version` test | P17 |
| R-C5-plan-1 (`:11`) | The pause has a way out | T10 | T10's three save cases | P9 |
| R-C5-plan-2 (`:430-440`) | Each page is parsed as it arrives; no cap on a shelf | T6, T7b | T7b's twelve-book equality test | P10 (three keys compared) |
| R-C5-plan-3 (`:379-401`) | One run drives every site; round-robin; one site's failure retires only it; `reauth` once | T7b | T7b's round-robin, retire and reauth tests | — |
| R-C5-plan-4 (`:326-337`) | The way out is a row in Settings and one command | (v0.4.4), T10 | v0.4.4's `app/tests/sources.rs`; T10's clear tests | P7 |
| R-C5-plan-5 (`:303-311`) | Expiry is read off the raw `Set-Cookie` line | T3 | T3's `Max-Age` and `Expires` tests | — |
| §2.3 (`:117-142`) | Three placeholder forms, five positions, header injection refused | T1 | T1's filling tests | P6 |
| §2.4 (`:144-180`) | The reply's shape, the scrub, `too_large`, the eight codes | T1, T4 | T1's reply tests; T4's failure tests | — |
| §2.5 (`:182-203`) | The budgets; every breach a named warning with a failure marker | T5, T7a, T7b, T8a, T8b, T9a, T9b, S2 | T5's budget test; T7a's sweep and 409 tests; the `FAILURE_MARKERS` tests of T7b, T8a, T8b, T9a and T9b (I3) | — |
| §2.6 (`:205-220`) | A dead cloud is one warning; a retry is a new run; nothing is half written | T5, T9a | T5's `Unavailable`; T9a's dead-service and dry-run tests | — |
| §3 (`:239-251`) | The rule, and refusal before the login is read | (v0.4.4), T4 | `site_table.rs:156`, `:207`; T4's store-saw-no-read test | P3 |
| §4 (`:313-318`) | Sign in again only on expiry, decided by the cloud from names and expiries | T3, T8a, T8b, T10 | T3's report, `forget` and open-forget-save tests; each plan's skip test; T10's save test; §11 step 4 | P22: and when the student saves a login |
| §4 (`:320-324`) | One item for a refused sign-in, never a loop | T9b | T9b's raise-once and paused tests | P8, P9; `refused` narrowed by P10 |
| §5 (`:343-352`) | Raw pages are never kept or logged | T7a | T7a's shape and log tests; §11 step 3 | — |
| §5 (`:353-364`) | The privacy page's new words | — | — | P18: parked, §15 |
| §6 (`:466-489`) | Three functions extracted; `done` equals the one-shot answer | T6, T7b | The 22 existing cloud tests unedited; T7b's equality test | P10, P20 |
| §6 (`:491-504`) | Discovery is a relayed job; three flags | T7b, T8a, T8b, T10 | T10's argv and no-client tests; each plan's discovery test | P14 |
| §7 (`:516-526`) | What is deleted, moved and kept | T1, T12, T13 | §9; T11's scan; the count in T12's report | P10 to P16 |
| §7 (`:538-541`) | `ureq` keeps `cookies`, gains no `json` | T11, T12 | T11's dependency pin | — |
| §7 (`:547-552`) | The engine's gate holds; `/relay` is gated | T7a, T9a | `entitlement_gate.rs` unedited; T7a's 402 test | — |
| §8 (`:567-577`) | The sentence about a site's terms | — | — | P18: parked, §15 |
| §9 (`:583-591`) | Loopback tests and the table's static test | T2, T4, T5 | §8's tests | P4, P5 |
| Ruling 30 (`roadmap:146-147`) | The relay comes first | this release | — | Draft E, §5.2 |

**The cloud design's rulings, row by row** (the design's own ledger, design `:632-661`). The design maps each row to
its sections; this table maps it to a task and a test. "Live" names the step of §11 that proves a row, and says why no
test can.

| Row | The ruling's sentence (design's words, shortened) | Task | The test that proves it | Changed by |
|---|---|---|---|---|
| R4-1 (`:636`) | Credentials never leave the machine; the cloud never holds a portal password | T1, T4, T5, T7a | **T5's `a_login_never_leaves_the_device`**; T7a's shape tests (no column holds one) | — |
| R4-2 (`:637`) | The fetch sequence moves out of `coursework.rs`, `zybooks.rs`, `vhl.rs` | T8a, T8b, T12 | T8a's and T8b's exact-request tests; T11's scan; T12's count | P10, P11 |
| R4-3 (`:638`) | The cloud's fetch scripts run without giving the client access to them | T7a, T7b, T8a, T8b | T5's batch test (the device sees one batch); T11's scan (the device holds no flow) | — |
| R4-4 (`:639`) | The device becomes a credential-substituting HTTPS relay | T1, T4, T5 | T1's filling tests; T4's order test; T5's batch test | P6 |
| R4-5 (`:640`) | The cloud composes method, URL, headers and body with placeholders | T1, T8a, T8b | T1's placeholder tests; T8a's and T8b's exact-request tests | — |
| R4-6 (`:641`) | The device substitutes, sends with a per-site jar, returns status, headers and body, minus `Set-Cookie` and captured values | T1, T4, T5 | T1's reply and URL-scrub tests; T4's loopback cookie test; **T5's `a_login_never_leaves_the_device`** | C1: the scrub covers `final_url`, redirects and headers |
| R4-7 (`:642`) | The cloud parses and composes the next step | T6, T7b | The 22 cloud tests unedited; T7b's equality test | — |
| R4-8 (`:643`) | A short sequence inside one slot; nothing fetches while the laptop is closed | T5, T9d | T5's budget tests; T9d's `slot_argv` test (the relay runs inside the `coursework` step, and no step is added) | P1 |
| R4-9 (`:644`) | A host allow-list per credential, enforced on the device | (v0.4.4), T4 | `site_table.rs:80`, `:207`; T4's off-list tests | P2, P3 |
| R4-10 (`:645`) | zyBooks `*.zybooks.com`; VHL `www.` and `m3a.vhlcentral.com` | (v0.4.4) | `site_table.rs:80` | Question 3 |
| R4-11 (`:646`) | Widened: every relayed request off the list is refused, placeholder or not | T4 | T4's off-list and redirect tests, with and without a placeholder | P3 |
| R4-12 (`:647`) | A compiled-in table; moved to the engine, imported by the app | (v0.4.4), T2 | `site_table.rs:80`, `:309`; T2's pins | P2, P4 |
| R4-13 (`:648`) | The one site-specific thing the client keeps; it holds against our own servers | T2, T4 | T2's pin (the public entry passes `sites::url_allowed`, and the relay names no other check); T4's tests, whose steps stand in for a hostile batch | P5 |
| R4-14 (`:649`) | The device knows no login flow, no URL and no parser | T12 | T11's scan; T12's count | P10, P11 (the readers move too); P21 (the table's files) |
| R4-15 (`:650`) | Narrowed: repairing a site is a deploy with no release | T7b, T8a, T8b | **Live, §11 step 6.** No test can: the claim is that a deploy reaches a build that is not changed or restarted. T7b's `plan_version` test proves only the half in the cloud | — |
| R4-16 (`:651`) | The frozen parsed references stay the server parsers' oracles | T6 | `parse_zybooks_test.ts:46`, `parse_vhl_test.ts:32`, unedited; §12, 4 | §9.2: after T12 the comparison is structural only |
| R4-17 (`:652`) | The jar is kept between slots; sign in again only on expiry; the report carries counts and expiries, no name, value or domain | T3, T8a, T8b, T9d | T3's `Max-Age`, `Expires` and report tests (the report's fields are named there); each plan's skip test; T9d's `--session-dir` test. The real lifetimes are **live, §11 step 4**: only a real site says how long it honours a sign-in | P22 |
| R4-18 (`:653`) | A failed login is one card, never a retry loop; Settings has the way out | T9b, T10 | T9b's raise-once, paused and `failed`-does-not-pause tests; T10's save tests | P7, P8, P9; P10's `refused` |
| R4-19 (`:654`) | Raw pages are parsed and not kept; the parsed rows persist in `relay_runs.parsed`, deleted with the row | T7a, T7b | T7a's shape tests and its "row deleted at `done`, `parsed` with it" test; T7b's shape tests through the real driver; §11 step 2 (the row came and went) | — |
| R4-20 (`:655`) | `coursework-discover` becomes a relayed job, plus three pre-vault flags | T7b, T8a, T8b, T10 | T10's argv and no-client tests; each plan's discovery test | P14 |
| R4-21 (`:656`) | The legal posture is unchanged; the site-terms sentence is legal copy | T4; parked | T4's sender is the only thing that sends a request. The sentence: none; parked, §15 item 6 | P18 |
| R2-a (`:657`) | Raw pages are the student's data; the policy gains one sentence | T7a; parked | T7a's shape tests (no page is kept). The sentence: none; parked, §15 items 1 and 2 | P18 |
| R3-a (`:658`) | The engine refuses a slot past the 72-hour grace | (inherited) | `entitlement_gate.rs:239`, `:323`, unedited by every task | — |
| R3-b (`:659`) | The fetch plans move to the cloud as data | T7b, T8a, T8b | T7b's `plan_version` test; T8a's and T8b's plan tests; T13's "every row with a login has a plan file" (§9.4) | — |
| R3-c (`:660`) | With the sequence server-side and gated, an orphaned binary ranks a hand-made folder | T12 | T12's no-account test (P12's line, exit 0, nothing changed); `a_vault_with_no_account_is_not_gated_at_all` (`entitlement_gate.rs:35`), unedited | P12 |
| R5-a (`:661`) | C5 replaces the on-device fetchers, after C3′ and before C4 and the pilot | T12 | T11's scan; T12's count | Draft E (§5.2). T12's merge is held by question 6 (review N5) |

---

## 11. The live proof

Run by the main session, never a subagent. A scratch profile, staging, the app driven through the DOM only, screenshots
by window handle. The logins are the development logins already kept on this machine; the session never prints one.
Steps 1, 2 and 6 are the roadmap's proof (`roadmap:1524-1526`). Steps 3 to 5 come forward from the old plan's gate
(old plan `:4741-4790`).

**The proof's vault is made through the app, not copied from a fixture.** `engine/tests/fixtures/vault-full/config/`
holds `events.yaml`, `ingest.yaml`, `planning.yaml`, `runners.yaml` and `week_template.yaml`, and no `coursework.yaml`
and no cloud config, so a slot on a copy of it reads no site and would compare two empty lists.

0. **The vault.** On the build before this release: a scratch profile signed in to staging; the development logins
   saved in Settings → Sources; the books and sections mapped. Then that vault is copied whole as the snapshot, and each
   build below runs on its own copy of it (`scripts\scratch-vault.ps1 -Source <the snapshot>`, `CLAUDE.md`, "Desktop
   safety").
1. **Before.** On the build before this release, one slot on the first copy. Keep the list of coursework notes it
   wrote (names and frontmatter). **It must hold at least one note from each site**, or the proof stops here: a
   comparison of empty lists proves nothing.
2. **Through the relay.** On this release, one slot on the second copy. The two sites are read through the relay and
   **the list is what it was before**: same notes, same frontmatter bytes, apart from ids and dates that differ by
   design, and again at least one note per site. **A `relay_runs` row is observed**: a read of the staging table while
   the slot runs shows the account's row, and a read after shows the count back where it started. Without that
   observation the comparison does not count, because the build might not have reached the relay.
3. **The wire, read.** The staging function's logs for that run show step ids, statuses, byte counts and times, and
   no page body, no cookie, no address holding a token, no login and no third party's error text. One of those in a
   log is a stop, not a note.
4. **How long a sign-in lasts.** A second slot at once: the logs show each plan skipped its sign-in. A third the next
   morning: record for each site whether it skipped or signed in again. The numbers go into `HANDOFF.md` whatever they
   are, and back to Quinn if question 4's 12 hours does not fit them.
5. **A refused sign-in, once** (only with Quinn's yes to question 10). On one site, save a wrong password in Settings →
   Sources. One slot: exit 0, one heads-up naming this computer, the site paused, **no second attempt** on the next
   slot. Then save the right password in Settings → Sources: the heads-up clears on the save, and the next slot reads
   the site again. One site, once, and stop at the first sign the site is blocking.
6. **Repair by deploy.** On staging, deploy a zyBooks plan that is broken on purpose (it asks for a wrong path). One
   slot: zyBooks fails with one named warning, VHL still reads, nothing is written for zyBooks. Deploy the good plan
   again. The next slot reads zyBooks, **with the same app build, never restarted for an update**.
7. **Discovery.** In a second scratch profile, the wizard's logins panel lists the books and sections through the
   relay (if U1 allows; else the proof says what was seen instead).
8. **Nothing left behind.** The scratch profiles, vaults, kept sign-ins, Credential Manager entries made for the proof,
   autostart entries and staging rows are removed, and the report says so.

The PR says what was run and what was seen, step by step.

---

## 12. Stop conditions

A task that meets one stops and reports to the main session. It does not work around it.

1. v0.4.4 is not on `main`, or a name in §3.2 is not there in the shape §6 uses. (T0; any task)
2. A task must change `sites::url_allowed`, add a `cfg(test)` to `sites.rs`, or add a row to `SITES`. (P5)
3. A task finds it must edit a contract-list file that §8 does not give it. The list, as v0.4.4 and v0.4.7 leave it:
   `engine/src/{write,journal,yamlemit,yaml,pystr,ledger,ids,provenance,approvals,sync,entitle,wincred,reconcile}.rs`
   and `app/src/{credentials,account,updates}.rs` (`CLAUDE.md:139-140`); `engine/src/credstore.rs` and
   `engine/tests/site_table.rs` (v0.4.4 plan `:75-77`; `site_table.rs` is given to T2 and T13 only);
   `engine/src/links.rs` and `engine/tests/task_links.rs` (v0.4.7 plan `:89`); the oracle, sync and entitlement tests;
   anything under `engine/tests/fixtures/`.
4. A frozen reference disagrees with a cloud parser after T6. The parser is wrong; nothing is regenerated.
5. `/ingest-coursework`'s own 22 tests need an edit to pass after T6. (P20)
6. `ureq` cannot do what the design reads from its source: parse a raw `Set-Cookie` line against an address, insert it
   into an agent's jar, or run with redirects off. (T3, T4; design `:295-311`.) The old plan warned that none of its
   code had been compiled (old plan `:1112-1119`).
7. A login, a capture or a cookie value appears in any test output, log line, error text or reply, on either side.
8. The wizard has no live membership or trial when it runs discovery. (U1; T10 is not dispatched; question to Quinn)
9. A "This computer only" vault resolves no client, so the relay would end its coursework. (U2; question to Quinn
   before T12)
10. *Removed in round 1 (review I6).* It was "a reply row's slug can write outside `tasks/`". It can today, and the
    guard is now T9c's own planned step, not a stop. The number is kept so the stops after it keep theirs.
11. A test in `coursework.rs` would be removed with no row in §9.3.
12. The staging platform refuses the results post below 1 MiB per response. (S2)
13. Quinn answers a question in §17 differently from its recommendation after the task that rests on it has started.
14. Any step would touch production, a tag, money, `CLAUDE.md`, `VISION.md`, `site/terms.html`, `site/privacy.html` or
    `PRIVACY_VERSION`.
15. T0 item 8 finds that VHL answered C18's wrong password without its `user_session` form, or did not record whether
    it did (review N3). T8b is not dispatched until the main session has redefined P10's VHL `refused`, in this plan,
    to the page that was seen. If C18 has spent its one attempt and the form's presence was not recorded, T8b waits
    for Quinn's answer to question 14.

---

## 13. What must not break

From the roadmap (`roadmap:1528-1531`), with where each is held:

- **A site login never leaves the device** (`VISION.md:184-187`). The one test that proves it end to end is T5's
  `a_login_never_leaves_the_device` (C1). Around it: T1 (filling, and the scrub of the body, `final_url`, redirects
  and headers), T4 (check before read), T5 (the first call's body), T7a (no column, no log), §11 step 3.
- **`coursework` always exits 0, and an empty parse is a failure, never an empty semester.** Every relay-era failure
  line holds one of `FAILURE_MARKERS` (`coursework.rs:1758-1770`), so the step WARNs and the line is not folded into
  `(+N more)` (`:1791-1798`): the device's own lines in T5, T9a and T9b, the cloud's in T7b, T8a and T8b, which read
  the markers out of `coursework.rs` as text (I3). `finishSource` keeps the "0 assignments parsed; treating as
  failure" rule (`handler.ts:187-189`), held by T6's unedited tests.
- **The engine gates itself after the 72-hour grace.** `entitle.rs` and `entitlement_gate.rs` are not edited.
- **Cloud calls from `coursework` stay transport, never judgment.** No model is called anywhere in the relay; the
  plans and parsers are plain code (design `:375-377`).
- **Nothing is built that only one student's account could use.** No host, book, section, school or account is
  written into a plan or a test beyond the two sites' own public hosts; the pretend pages are made up in the tests.
  Question 3 is here for the same reason.

And from `CLAUDE.md`:
- `coursework-discover` never writes; it exits 0.
- Every note write goes through `write`, journal first. The relay writes no note; the un-pause is one journaled
  clear as the student.
- All JSON the engine writes goes through `ledger::dumps_value`.
- Tests never leave the machine. Tests that touch the real Credential Manager hold `CREDMAN_LOCK`; the relay's tests
  use a fake store and touch it not at all, DPAPI's own tests aside (they seal bytes, not credentials).
- TLS through `rustls`; no `tauri` in the engine; no new HTTP crate (`no_cloud_sdk_enters_the_engine` names `reqwest`,
  `hyper`, `isahc` and `curl`, `dependency_boundary.rs:118-122`); no `cookie_store` as a direct dependency (T11's new
  pin; that test names no cookie crate today).
- The eight Python-written references and the three read-model references are untouched.
- Run records, `journal::VIAS` and note frontmatter keep their bytes: the run's steps are still named by site id
  (`coursework.rs:1979`), and no new `via` is added.
- 0 warnings.

---

## 14. What waits for Quinn's word, and the checkpoints

### 14.1 What waits for Quinn's word

**Nothing in this plan moves money.** It changes no price, no checkout, no Stripe object and no rule about who is a
member. `/relay` is gated by the check `/ingest-coursework` already uses (F32).

Each row below is an act no task and no agent does on its own. A task that reaches one stops (§12, 14).

| # | The act | Why it is Quinn's | When it comes due | Until then |
|---|---|---|---|---|
| W1 | **Production: apply the `relay_runs` migration** (P17) | Production | After the live proof passes on staging (§11) | Staging only (S1) |
| W2 | **Production: deploy the `relay` function with its two site plans** | Production | With W1, the migration first | Staging only |
| W3 | **Production: deploy `ingest-coursework` as T6 leaves it** | Production. Every shipped build posts to this function (P20). T6 must leave its answers byte for byte the same, and its 22 tests prove that unedited (§12, 5), but it is still a deploy of the function live builds use | Any time after T6 passes review; no later than W2 | Production keeps today's function |
| W4 | **The tag `v0.4.10`** | Every tag is Quinn's (`HANDOFF.md:29`); releases are CI-only on a `v*` tag (`CLAUDE.md`) | **After W1 and W2.** A build that calls `/relay` where the function is not deployed reads no coursework: one named warning a slot, exit 0, nothing written. So production comes first and the tag second | Work merges to `main` as it passes (Quinn's third steer) |
| W5 | **Every later production deploy of a site plan** | Production. This is the release's whole point, a broken site repaired by a deploy and no app update, and each repair is a production step | Each time a site changes its page | This plan asks for no new rule. Who may deploy a repair, and how fast, is worth one line in the pre-pilot pass (§15, item 9) |
| W6 | **Draft E's signature** | Signed text: a marker on the cloud design's ruling 5 and on ruling 10's Launch bullet (§5.2) | The pre-pilot pass, if question 6 is answered yes | No task writes in the cloud design. T12 does not merge before question 6 is answered |
| W7 | **`site/privacy.html`, `site/terms.html`, `PRIVACY_VERSION`, the wizard's lede** | Published and accepted text (Quinn's second steer) | The pre-pilot pass (§15) | Not edited by any task |
| W8 | **`CLAUDE.md` and `VISION.md`** | A rule file and the vision. No agent message can change `CLAUDE.md` | When Quinn chooses; 14.2 lists the lines | Not edited by any task (T14) |
| W9 | **Whether three relay files join the contract list** (question 13) | A change to a `CLAUDE.md` rule | After the release ships | The plan treats them as if they were on it: every diff to them is **CR** |
| W10 | **One wrong password, on purpose, on one of Quinn's own accounts** (§11 step 5) | Quinn's account, and a site could lock it | Before the live proof | Step 5 is left out and the PR says so |
| W11 | **Fable for any delegated agent** (question 11) | "`max`, and Fable for any delegated agent, are Quinn's call" (`CLAUDE.md:155`) | Now | The map: nothing delegated runs on Fable. Quinn's words, if they exist, are recorded with their date in `HANDOFF.md` before a dispatch uses them |
| W12 | **One more wrong VHL password, on purpose** (question 14), only if C18 ran without recording the page's form | Quinn's account, and a site could lock it | Before T8b is dispatched | T8b is not dispatched (§12, 15) |

Staging is the main session's alone: S1, S2 and every step of §11. No subagent holds a session, a login or a token, and
no subagent runs a deploy.

### 14.2 The lines in `CLAUDE.md` and `VISION.md` this release touches

Read in this worktree. None is edited by a task. Quinn words any change.

| Line | What it says | After this release |
|---|---|---|
| `CLAUDE.md:91-93` | "Cloud calls from `ingest`, `coursework` and `rank` are **transport only**, never judgment" | Still true: no model is called. But the cloud now also says which page to ask for. Suggested addition, Quinn's to word: "the cloud composes each request to a homework site and the device sends it; the device names no site address outside `engine/src/sites.rs`" |
| `CLAUDE.md:12-15` | The two frozen references `zybooks-parsed-reference.json` and `vhl-parsed-reference.json`: "If the engine disagrees with one, the engine is wrong" | The rule holds and nothing is regenerated. But after T12 the engine no longer reads these two; only the cloud parsers' tests do (`parse_zybooks_test.ts:51`, `parse_vhl_test.ts:37`), and they compare field by field, not byte for byte (§9.2). The sentence wants "the engine or the cloud parser", and Quinn may want it to say that the comparison of these two is structural |
| `CLAUDE.md:78-80` | `coursework` and `coursework-discover` always exit 0; an empty parse is a failure | Still true, unchanged (§13) |
| `CLAUDE.md:94-99` | The slot's six steps | Still true. The relay runs inside the `coursework` step (P1) |
| `CLAUDE.md:103-108` | Where credentials and app data live | Still true for logins. One fact is new and is not stated anywhere in the file: kept sign-ins live under the profile's app data, sealed, and never in the vault (C5-D4). Suggested addition, Quinn's to word |
| `CLAUDE.md:138-140` | The contract list | Question 13 |
| `CLAUDE.md:204` | "portal credentials never leave the device — fetch on device, think in the cloud" | Still true, and now exact |
| `VISION.md:185-187` | "Portal credentials never leave the student's machine" | Still true. It is this release's first must-not-break |
| `VISION.md:237-238` | "the relay fetch and two-desktop sync ship before" Launch | Still true. Ruling 30 moves the relay earlier, which this sentence allows |

`CLAUDE.md:104` also names `wincred.rs` as the engine's reader. That goes stale with v0.4.4's credential interface, not
with this release; it is listed here only so nobody thinks the relay missed it.

### 14.3 The checkpoints

Every review report lands in `docs/reports/`, named by date and task.

| # | When | Who | What is checked | What cannot start before it |
|---|---|---|---|---|
| C0 | Now | `reviewer`, then one re-review | This plan. Start with §6 against §8, then P10, P22 and P5, then §16. What is open after the second round goes to Quinn as a short list | T0 |
| C1 | After T0 | The main session | The reads are in the lane's progress file: v0.4.4 on `main` by name, U1 to U5 and U10 answered, Quinn's answers so far | Wave 1 |
| C2 | After waves 1 and 2 | `contract-reviewer` | T1, T3, T4, T5, T7a and T7b **read together**, as the one path a login and a cookie travel, not six diffs | S1 |
| C3 | After S1 and T9a to T9d | The main session | One slot against staging on a scratch vault. The function's logs are read for what must not be in them (§11 step 3) | Wave 4 |
| C4 | Before T12 merges | `contract-reviewer`; Quinn for question 6 | Question 6 answered. S2 done. T12's report matches every removed test to its row in §9 | The deletion |
| C5 | After T15 | `reviewer` on the branch, `contract-reviewer` on every **CR** diff, then the main session | The whole-branch review, then the live proof (§11). The PR says what was run and what was seen | The PR is called ready |
| C6 | After C5 | Quinn | W1 to W4, in that order | A release |

---

## 15. Before the pilot

Parked by Quinn's second steer. **Nothing in this section holds a task, a merge or the tag.** It is the list the
pre-pilot pass starts from for this release, to be folded into
`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md` by T14. Each item says what the page says today, what this
release makes of it, and the draft that already exists. Every draft is a draft: Quinn words it, and where the roadmap
says so it goes in the lawyer's packet (`roadmap:1516-1517`).

**1. The privacy page's definition of "Your coursework logins"** (`site/privacy.html:83-84`).
- *Today:* "Knowlu signs in to zyBooks and VHL from your PC, with your credentials. The site's reply, which is its own
  record of your assignments in its own format, is sent to our server. The server reads the assignment list out of it
  so that one parser can serve everyone, sends the list back to your computer, and keeps none of the reply. The
  password stays on the machine, and there is no column in our database for one."
- *After this release:* nothing in it becomes false about the password. Two things it does not say become true: our
  server now says which page the computer asks for, and what goes to the server is every page of the visit, the
  sign-in's answer included (with its cookies removed and any token blanked out), not one record of assignments.
- *The design's draft* (design `:356-360`), in substance: "our servers compose each request and your PC makes it; your
  password is filled in on your machine, at the last moment, and only ever into a request to that site itself — Knowlu
  refuses to send it anywhere else, including to us. The page that comes back is read on our servers so one parser can
  serve everyone, and thrown away as soon as it has been read."
- *The old plan's fuller draft* is at old plan `:4461-4467`. It was written against an older page (`:38` then), so the
  pass re-fits it to today's sentence.

**2. The privacy page's "Coursework logins" bullet, under what stays on the computer** (`site/privacy.html:65`).
- *Today:* "Windows Credential Manager, under `knowlu/<profile>/<source>`. Never in the vault, never in a backup, never
  in a log, and never on our servers."
- *After this release:* true, and incomplete. The computer now also keeps each site's sign-in cookies, sealed, so that
  Knowlu signs in once and not on every run (C5-D4).
- *The draft* (old plan `:4472-4475`): "The sign-in cookies those logins produce stay here too, sealed so that only
  this Windows account on this machine can read them, so that Knowlu signs in to a site once rather than on every
  run."
- *One thing for the pass to notice.* The page already uses "kept sign-ins" for something else: the school sign-in
  for grades and the saved mail sign-in, "kept in a browser profile on this computer" (`site/privacy.html:117`,
  `:227`). The relay's kept sign-ins are a third kind, kept a different way. The page should not let one phrase mean
  both.

**3. The privacy page's security line** (`site/privacy.html:227`): "Portal passwords are the clearest case of all: they
are never sent to us, so there is no server anywhere holding one". It stands as written, and is now enforced by the
table of addresses in the app (design `:361`). No change; listed so the pass sees it was read.

**4. The bump itself: B3 and `PRIVACY_VERSION`** (`app/src/account.rs:25`; `roadmap:685`).
- The roadmap gives this release the bump B3. This plan does not build it (P18).
- Quinn has already answered how B2 words the relay: "Precise now, short bump later (Recommended)"
  (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md:23-24`). So the pass decides one thing only: which release
  carries the short bump. Items 1 and 2 are its whole content.
- *The fact the pass should have in front of it:* from the day v0.4.10 is tagged, items 1 and 2 describe a narrower
  mechanism than the one running. No password sentence is false. With no users before the pilot (Quinn's first steer),
  nobody is asked to accept the page in between.

**5. The terms' sentence on how Knowlu signs in** (`site/terms.html:69`): Knowlu may "use the zyBooks and VHL logins you
saved on this computer". Still true: the login is used on the computer and nowhere else. No change from this release.

**6. The sentence about a site's own terms** (design `:567-577`).
- *What the design says:* that no sentence in the app or the site tells a student that using a site login this way
  sits against that site's own terms; that the relay therefore **writes** one; that it is legal copy for Quinn and the
  lawyer; and that Quinn may instead rule the existing words are the disclosure.
- *What has changed since:* the published terms now carry one. "zyBooks' and VHL's own terms restrict automated access
  to their sites; read them before you connect either" (`site/terms.html:74`). The app still carries none: the
  wizard's logins panel says only where a login is stored (`app/static/js/wizard.js:80`), and that sentence stays true
  under the relay.
- *The design's drafted sentence for the app,* as the old plan words it (old plan `:980`): "Knowlu signs in to these
  sites the way you would: the request is made from your own PC, on your instruction, with the login you saved here,
  and the site sees your computer and your session rather than ours. Some schools' sites ask you not to use an
  automated tool on them; if yours does, that is between you and them, and you can leave a login blank and add the
  work by hand."
- *What the pass decides:* whether the terms' sentence is the disclosure, or the app's login panels gain one too.
  **Recommendation for the pass: the terms' sentence is the disclosure, and the lawyer reads it with the packet.** It
  already says the thing the design found missing, and a second wording in the app is a second sentence to keep true.
  If the lawyer wants it at the point of sign-in, the draft above is the starting text, and it goes on v0.4.4's login
  panel as well as the wizard's.
- No task here adds, edits or pins either sentence.

**7. Draft E** (§5.2). If Quinn answers question 6 with yes: the text is written and signed in the pre-pilot pass with
Drafts A and C. It is two markers and no new promise: one on the cloud design's ruling 5 (`cloud design:524-531`), one
on ruling 10's Launch bullet (`:624-628`), each saying the relay ships at v0.4.10 by ruling 30. `HANDOFF.md:587-590` is
marked by T14, since `HANDOFF.md` is not signed text.

**8. The Mac** (§4). Two things are owed before a Mac build ships, both v0.4.23's:
- the seam that seals kept sign-ins is filled, by whatever question 7 decides after the Keychain spike
  (`roadmap:1058`). Until then a Mac keeps none on disk;
- the privacy bump B6 already plans to say "how a kept sign-in is protected there" (`roadmap:688`). The relay's kept
  sign-ins are part of that sentence.

**9. Who repairs a site in production, and how fast** (W5). Not wording, but it belongs to the same pass, because it
only matters once students depend on it. Today every production deploy waits for Quinn's word. After this release a
site that changes its page is fixed by one function deploy, and the fix is only as fast as that word. This plan asks
for no change. The pass may want a standing rule for plan-only deploys.

**10. "Privacy bump #2"** (`HANDOFF.md:597`) stays its own Launch item. Nothing here needs it and nothing here moves it.

---

## 16. Not verified

Each line is something this plan relies on and could not confirm by reading. The reviewer starts here. "Settled by"
names the read or the run that closes it, and who does it.

| # | What is not confirmed | What rests on it | Settled by |
|---|---|---|---|
| U1 | That the wizard's logins panel runs discovery **after** the account holds a live membership or trial. `/relay` is gated, so discovery through it needs one | T10; §11 step 7; P14 | T0, item 4: read `app/src/onboarding.rs:95`, its callers and the wizard's step order. If the answer is no, T10 is not dispatched and the question goes to Quinn (§12, 8) |
| U2 | That a vault set to "This computer only" still resolves a cloud client. If it does not, P12's line ends coursework for that student | P12; T12 | T0, item 5: read `cloudmodel::resolve` (`engine/src/cloudmodel.rs:164`) and what the sync choice changes. A "no" goes to Quinn before T12 (§12, 9) |
| U3 | v0.4.4's `sites::RowOutcome`, `sites::apply_login_signal`, `sites::status` and `app/src/sources.rs`, **as built**. The lane did not hold them when it was read; they are cited from the v0.4.4 plan (`:498-519`, `:565-600`) | P7, P8, P9; T9a, T9b, T10; §6.2 | T0, item 1, by name, once v0.4.4 is on `main`. A name or shape that differs is corrected in §6 before any dispatch |
| U4 | Whether VHL's dashboard host is the same for every student (this is the v0.4.7 plan's own U4, `:308-335`) | Question 3; rule 1 | v0.4.7's T0, a live read by the main session. T0 here copies its answer, or its default |
| U5 | That `<data_dir>/sessions` is inside the folder Delete my data removes | F29; T9d's F29 test | T0, item 6: read `delete_local_data` (`app/src/account.rs:1740`) and where `slot_argv` gets `data_dir` |
| U6 | The name of the `windows` crate feature that holds the DPAPI calls. Expected `Win32_Security_Cryptography`; that is from memory of the crate, not from its source here | F20; T3 | T3, by compiling. If the feature pulls a new crate into the lock file, T3 says so in its report |
| U7 | "The two-desktop session's G1–G4" (`HANDOFF.md:590`). No tracked file under `docs/` or `HANDOFF.md` defines them. The G-numbers that were found belong to other work (`HANDOFF.md:469-471`; the C3 ledger's own) | §5.3: whether one of them names the relay | Quinn or the main session names the document. If it is an untracked ledger, the main session reads it at C1. Until then they stay with two-desktop |
| U8 | The old plan, outside the ranges read (its head names them). Unread: most of its task bodies, which hold pre-written code that was never compiled (old plan `:1112-1119`); its fix-round resolutions from `:4846` on; and the old plan's review report (`docs/reports/2026-09-17-c5-relay-fetch-plan-review.md`). Also: the old-plan line cites in this plan were read by its author only. Round 1's fact check re-opened six (`:970`, `:980`, `:3981`, `:4319`, `:4445`, `:4835-4836`) and they held; the rest have had no second reader | Nothing here takes code from them. The risk is a trap a fix round found and recorded only inside a task body, or an old-plan cite that points a line off | The reviewer at C0's re-review reads that report's findings list against §2 and §12 and spot-checks more old-plan cites. Each builder reads the old plan's task for its own piece as background, and reports anything it contradicts |
| U10 | How each site answers a wrong password: in the page, or with an HTTP status. For VHL, also whether the answer to the form post holds the `user_session` form, which C18's error line cannot show (`vhl.rs:509-512`; the only evidence today is the test comment at `vhl.rs:1118-1119`) | The outcome `refused` in T8a and T8b; the pause | v0.4.4's C17 and C18 (v0.4.4 plan `:296-305`), run by the main session. T0, item 8, copies the result, and for VHL records the form's presence and the HTTP status from C18's one attempt (review N3). Absent or not recorded: §12, 15, and question 14 |
| U11 | What the privacy spec's D5 says in full. Quinn's answer to it is quoted from the parked note (`:23-24`); the spec is on an open PR and was not read | §15, item 4 | The pre-pilot pass |
| U12 | That `ureq` 3.4 does the three things the design reads from its source: parse a raw `Set-Cookie` line against an address, insert it into an agent's jar, and run with redirects off (design `:295-311`). Not re-read here | T3, T4 | T3 and T4, by compiling. A "no" is a stop (§12, 6) |
| U13 | Line numbers in files other lanes are changing: the v0.4.4 lane, and the v0.4.6, v0.4.7 and v0.4.8 plans as cited in §3.1 and §9 | Nothing, if each task finds its target by name | T0 records the case; T9a to T9d and T12 find every function and test by name, never by line |
| U14 | The staging platform's real ceiling on one post | The 16 MiB results post (design `:193`) | S2 |
| U15 | How long each site's sign-in really lasts | Question 4's 12 hours | §11 step 4 |

**Verified here, and worth saying because the old documents had them wrong or unsaid:**
- The two reader files hold 44 and 40 tests today (a count of `#[test]` in each file).
- `calfeed.rs:993` calls `zybooks::scrub`. The design and the old plan name one outside caller; there are two (F7).
- The only readers of the two frozen parser references, outside the files being deleted, are the cloud parsers' tests
  (`parse_zybooks_test.ts:51`, `parse_vhl_test.ts:37`).
- The published terms already carry a sentence about the sites' own terms (`site/terms.html:74`; F38).
- **U9 is settled, and is no longer listed above** (review I6). Nothing on the device refuses a reply row's slug today:
  `assignment_from_row` takes it as sent (`coursework.rs:893`), the note path joins it raw (`:588`, `:542`), and
  `write::create` checks only that the path stays inside the vault (`write.rs:472`; `ids::inside_vault`,
  `ids.rs:255-267`). The device parsers clean a configured slug (`../../evil` becomes `evil-hw-07`, `zybooks.rs:1050`;
  `vhl.rs:1035`), but only on the local path.
  The guard is T9c's planned step.

---

## 17. Questions that are Quinn's

Fourteen, each with one recommendation. The first five are the design's own (design `:609-617`), in its order and
with its recommendations.

Two kinds of line close each question. **Holds** names work that does not start, or does not merge, until Quinn
answers. **Built to** means the task is built to the recommendation without waiting, and names what a different answer
would change; a different answer after that task has started is a stop (§12, 13). Three questions hold something: 9
holds wave 3, 12 holds one call in wave 4, 6 holds the deletion's merge. Question 14 holds T8b, in wave 2, and only in
one case. None holds wave 1.

**Not asked, because Quinn has ruled:** that the relay comes first (ruling 30, `roadmap:146-147`); the relay's design
and its eight decisions (signed); that work merges as it passes and tags come later; that terms, privacy and wording
wait for one pass before the pilot; that Drafts A and C are built on rulings and signed in that pass; how B2 words the
relay ("Precise now, short bump later"); that production and every tag wait for Quinn's word.

**1. Is a raw page from a site ever kept after the run that read it?**
The choice: never, or for a short window (say 24 hours) when a page fails to parse, so the page that broke can be read.
**Recommendation: never.** The issue report already carries a page to a person, with the student's consent and a
preview. Keeping pages would add a table, a purge job and a privacy sentence, and none of those is in this plan.
*Built to:* never. A different answer adds work to T7a and a new item to §15.

**2. When a site refuses a student's login, does Knowlu stop trying that site until the student signs in again, or try
again on every run?**
**Recommendation: stop (pause).** One refusal, one heads-up, no more attempts until the student saves a login in
Settings → Sources. Trying a wrong password twice a day is how an account gets locked. The other site keeps being
read. P9 says exactly how the pause ends. Only a rejected sign-in pauses; a page that is not a signed-in student's for
another reason is a warning and no pause (P10).
*Built to:* pause (T9b). A different answer after T9b has started is a stop (§12, 13); then P9's first two bullets come
out and nothing else changes.

**3. Which addresses may a VHL login be sent to: the two exact hosts in ruling 4, or any host under
`vhlcentral.com`?**
**Recommendation: the two exact hosts, unless the live read (U4) finds a student's VHL dashboard on a third host. Then
widen before any build.** Today's reader fetches whatever dashboard address the page gives it. The relay will refuse an
address that is not in the table. If the dashboard's host differs between students, two exact hosts would break VHL
for some of them, and fixing it would mean an app update, which is the thing this release exists to end.
*Built to:* the two exact hosts, which is what v0.4.4's table already holds. Widening is one row of that table and one
pin in its test, both `contract-engineer`'s, and no relay change.

**4. How long does Knowlu reuse a kept zyBooks sign-in before signing in again?**
**Recommendation: 12 hours.** With two runs a day, each sign-in is used at most twice. The live proof measures how long
the site really honours one (§11 step 4), and the number comes back to Quinn only if 12 hours does not fit.
*Built to:* 12 hours. It is one number in the cloud's zyBooks plan (T8a), so changing it later is a deploy.

**5. How long may one relay run take?**
**Recommendation: 10 minutes.** The scheduler stops any step at 20 (`app/src/scheduler.rs:28`). Ten keeps the relay
from ever being the thing the scheduler kills, and leaves room for a slow site.
*Built to:* 10 minutes (T5 on the computer, T7a in the cloud).

**6. Does amendment Draft E follow Drafts A and C: built now on ruling 30, written and signed in the pre-pilot pass?**
Draft E records that the relay ships at v0.4.10 and not at Launch. The signed cloud design still files it under Launch
(`cloud design:624-628`), and the roadmap asked for E's signature before this re-cut (`roadmap:2273`). Quinn's answer
of 2026-12-02 named A and C only.
**Recommendation: yes.** Ruling 30 is Quinn's own. Draft E is two markers and makes no new promise to a student.
Waiting for a signature would hold twenty tasks for it.
*Holds:* T12's merge, the deletion. Everything before it only adds files, so it starts either way.

**7. On a Mac, what seals the kept sign-ins?**
Windows has a built-in way to seal a file to one user of one computer. A Mac's equivalent is the Keychain, and whether
the engine can read a Keychain item without a prompt is not known until a build signed with the real certificate
exists (`roadmap:1058`).
**Recommendation: decide it in v0.4.23's spec, after that test. Until then a Mac build keeps no sign-in on disk.** It
signs in on every run instead, which costs nothing today because a Mac build cannot read a login at all before
v0.4.23 (§4).
*Holds:* nothing in this release. T3 builds the seam with that answer behind it.

**8. On a Mac, what does Knowlu call itself to a site?**
Today every request says, in effect, "a Windows computer, Knowlu" (`engine/src/zybooks.rs:42`). Two tests hold that
string to being honest. On a Mac it would not be.
**Recommendation: the app tells the cloud which system it is on, and the cloud writes the string from that. On Windows
the bytes stay exactly today's.** It is one field now, and no relay change at v0.4.23.
*Built to:* the recommendation: one field in T5, the string in T8a and T8b.

**9. May "how much of this is done", and each task's link, come from our cloud's answer, with the computer checking
each one before using it?**
The design has the computer read nothing from a page. Since then the computer learned to read how much of each
assignment is done, and v0.4.7 adds each task's link. Both readers sit in the files this release deletes. v0.4.7's note
decided "the device never takes a link from the server's reply" (`docs/specs/2026-12-02-open-on-a-task-design.md:105-130`).
After the relay there is no reader left on the computer to take one from.
**Recommendation: yes.** The cloud sends both. The computer keeps the check: a figure must belong to a site the run
asked about and be a sane number (P10); a link must pass v0.4.7's own check and point at that site's own hosts (P11).
A wrong or hostile server could then write only a link to the site the task came from. Keeping the readers on the
computer would break ruling 4 ("The device knows no login flow, no URL and no parser") and this release's proof.
*Holds:* wave 3, from T9a, where the computer first takes figures from the answer; T9c adds the checks before anything
leaves the lane. T6 ports the readers to the cloud before that; a ported reader nothing calls does no harm. The links
half applies only if v0.4.7 is on `main`.

**10. May the live proof save one wrong password, on purpose, on one of Quinn's own site accounts?**
It proves the pause: one refusal, one heads-up, no second attempt, and the repair through Settings → Sources. One site,
once, stopping at the first sign the site is blocking. The old plan asked the same (old plan `:4776-4788`).
**Recommendation: yes, on whichever of the two sites Quinn would mind less being locked for a day.** If no, step 5 of
the proof is left out, the PR says so, and the pause rests on its tests alone.
*Holds:* step 5 of the live proof, and nothing else.

**11. Should any delegated work on this release run on Fable this week?**
**Answered 2026-12-03: no.** Quinn, in the session that dispatched this plan: "i used my fable reset now, so no need
to use it excessively anymore". The standing map holds and nothing delegated runs on Fable. What follows is the
question as it was asked.
The dispatch that started this plan carried a line attributed to Quinn: "Use more fable for the rest of this week; I
have a fable reset I want to use". It is recorded nowhere in the repository, and `CLAUDE.md` makes Fable for any
delegated agent Quinn's call (`CLAUDE.md:155`). If Quinn wants it, the places it would pay most are the plan's
re-review and the tasks marked **CR** with their contract review; routine edits, docs and searches gain nothing.
**Recommendation: the dispatched map holds and nothing delegated runs on Fable, unless Quinn's own words are recorded
first, with their date and source, in `HANDOFF.md`.** Then those words say which roles and through which day.
*Holds:* nothing. Until then the map in "Who runs what" is used. It only chooses which model runs a task; it changes
nothing a task builds.

**12. When a student saves a new login for a site, does Knowlu throw away the sign-in it had kept for that site?**
The design keeps a sign-in until it expires. It was written when a login could not be changed after setup. Now it can
(Settings → Sources), so a student who switches accounts could keep seeing the old account's work until the kept
sign-in runs out (P22).
**Recommendation: yes, throw it away on every save.** A kept sign-in belongs to the login that made it. The cost is
one extra sign-in.
*Holds:* T10's call to it (wave 4). T3 builds the function either way.

**13. Do the three relay files that touch a login or a cookie join the contract list once the release has shipped?**
`engine/src/relay/fill.rs` (puts the login into a request), `exec.rs` (checks the address before the login is read)
and `session.rs` (seals the kept sign-ins). On the list, only `contract-engineer` may edit them and every diff gets
the contract review.
**Recommendation: yes, after v0.4.10 ships, in the same edit of `CLAUDE.md` that records §14.2's lines.** They are the
places where a silent error sends a login to the wrong address. Until then this plan treats every diff to them as
contract work anyway.
*Holds:* nothing in this release. It is a rule change, so it is Quinn's.

**14. If VHL's wrong-password check (v0.4.4's C18) was run without recording which page VHL showed, may the main
session make one more wrong-password VHL sign-in to see it?**
**Its premise, 2026-12-03:** C18 ran that day, one attempt, and kept only Knowlu's own error line (the missing
schools list, the line a refused password and a changed page share). It did not record which page VHL showed. So this
question stands, and it holds T8b's dispatch.
Knowlu's error line is the same for a refused password and a changed page, so it cannot show what VHL answers a wrong
password with. That page is what T8b calls `refused`, the outcome that raises the heads-up and pauses VHL (P10). The
attempt would be one only, on the same development account and under a scratch target, as C18 did, recording only whether
VHL showed its login form again and the HTTP status, and keeping no page.
**Recommendation: yes, once.** Without it, T8b's `refused` rests on one comment from the old Python port, and a wrong
guess means either a wrong password tried every slot, the lockout question 2 exists to prevent, or VHL paused on
every page change.
*Holds:* T8b's dispatch, and only if C18 ran without recording the page (§12, 15). If C18 recorded it, or has not run
yet and records it then, this question falls away.

---

## What round 1 changed

Against `docs/reports/2026-12-02-v0410-relay-recut-review.md` (FAIL) and its fact check. Every finding is applied; none
was found wrong about the code.

**The review**
- C1: `shape` scrubs `final_url`, every redirect location and every header value (§6.1, §6.2); T1 tests a capture in
  the URL; T5's `a_login_never_leaves_the_device` is the end-to-end test, cited in §10 (C5-D5, R4-1, R4-6) and §13.
- I1: the "Fable, this week only" bullet is gone; nothing delegated runs on Fable (head, W11, question 11).
- I2: §10 has one row per R4-1 to R4-21, R2-a and R3-a to R3-c, with task and test; R4-15 and the real lifetimes of
  R4-17 are live, with the reason.
- I3: the paused, `Unavailable` and `Abandoned` lines hold a marker (P9, T9a, T9b); T7b, T8a and T8b read
  `FAILURE_MARKERS` as text; §13 says so.
- I4: P10 defines `refused` as the sign-in's own rejection; every other shape is `failed` and pauses nothing; §9.1,
  T8a and T8b pin each branch; the cost against v0.4.4 is stated.
- I5: T7 is split into T7a (wave 1) and T7b, the driver, which waits for T6 (wave 2); §7, §6.3, S1 and C2 follow.
- I6: T9c builds the slug guard, test first; stop 10 is removed (number kept) and U9 is settled in §16.
- I7: §11 makes the vault through the app, snapshots it, and requires a note per site and an observed `relay_runs` row.
- I8: `forget` leaves a marker and `save` writes only an unchanged file (P22, §6.2, T3's open-forget-save test, T10).
- I9: T9 is four tasks, T9a to T9d, in order; every reference to T9 is re-pointed; T9d is not CR.
- M1: stop 3 lists the whole contract list as v0.4.4 and v0.4.7 leave it.
- M2: T11's scan walks `engine/src/` recursively and stops at each test module.
- M3: P16 and T11 say the needle changes to the TypeScript form, and that engine tests then read `cloud/`.
- M4: P14's bullet says v0.4.4's check has no `--vault` and T10 adds it.
- M5: T9d's F29 test is in `app/tests/account.rs`, with an empty session target and so no lock.
- M6: T4 lists the `User-Agent` test.
- M7: question 2 is built to "pause" (T9b) and a different answer is a stop; §0, §5.1, §7 and §17 follow.
- M8: §3.1 cites the dispatch and the five lanes' documents, and says what `HANDOFF.md:30-34` does say.
- M9: §3.1 and T1 say T1 does not wait for v0.4.7 and `integrator` rebases whichever lands second.
- M10: T3's record goes through `ledger::dumps_value`; §6.2 says no header is marked secret.
- M11: T2's second pin is wave 1 and its first wave 2.

**The fact check: wrong**
- Fable row for `planner` and `debugger`: removed with I1; the map's row matches `CLAUDE.md:130`.
- W11's quote: now `CLAUDE.md:155`'s own words.
- §3.1's cite: fixed with M8.
- P16's "same assertion": fixed with M3.
- P14's `--vault`: fixed with M4.
- §7's `vhl.rs`: v0.4.7 only; `zybooks.rs` v0.4.4 (T4b, T5) and v0.4.7.
- F12: both paths read completions (`coursework.rs:773`, `:803` added).
- F32: blocks at `config.toml:106-165`; the gate holds for the coursework functions only; P14 and §14.1 follow.
- §13's cookie crate: the boundary test names HTTP crates only; the `cookie_store` pin is T11's.
- U9: settled with I6 (`coursework.rs:893`, `:588`, `:542`; `write.rs:472`).
- F1: `ingest` and `judge` are conditional (`scheduler.rs:538`, `:541-550`).
- §1's untracked ledger: the claim is dropped and marked `unverified`.

**The fact check: missing**
- `parse_duration_hours`' seven tests: a §9.3 row; T6 adds the three inputs the cloud lacks.
- The bad-timezone test (`:4229`): a §9.3 row, re-pointed in T9a at `client.timezone`.
- No byte-for-byte comparison after T12: said in §9.2, with the decision and why; §14.2 and R4-16 note it.
- The comment list: `parse_zybooks.ts:1`, `parse_vhl.ts:2` and `:5-7`, `parse_zybooks_test.ts:9` added to T12 and
  §9.5; §7 lets T12 touch `ingest-coursework/` comments.
- `origin/main` moved to `cbe4b683`: the head says so, as the fact check found it (not re-checked: no shell).
- The old plan's size and unspot-checked cites: the size is now a line count read here; U8 names the cites with no
  second reader.

---

## What round 2 changed

Against `docs/reports/2026-12-02-v0410-relay-recut-rereview.md` (FAIL). **Round 2 was the last review;** what is
still open is in §17, for Quinn. Every finding is applied; none was found wrong about the code.

- N1: `shape` also scrubs every capture its own step takes (§6.2); T1 adds a unit case; T5's test echoes the capture
  on the capturing step's own reply, in a header, a second body field, a `Location` and `final_url`.
- N2: discovery's `done` carries `outcomes` (§6.1), made and tested by T7b, T8a and T8b; T10 reads only that field,
  never the `errors` text (P9, T10).
- N3: T0 item 8 records whether VHL's wrong-password answer holds the `user_session` form, and its status; new stop 15
  holds T8b until it is known; U10 updated; new question 14 and W12 cover the case where C18 ran without recording it.
- N4: an absent or unknown outcome is `Failed` with one marked warning; T9b tests both (T10 reads it the same way).
- N5: §10 gains the R5-a row: T12; T11's scan and T12's count; Draft E; held by question 6.
- N6: every relay function that takes the check is `pub(in crate::relay)` or `#[cfg(test)]` (P5, §6.2); T2 pins that
  no file outside `relay/` names one.
- N7: `slot_argv` builds `<data_dir>/sessions` itself, and T9d's test asserts that exact value and that it is not
  under the vault; T9d stays at medium.
