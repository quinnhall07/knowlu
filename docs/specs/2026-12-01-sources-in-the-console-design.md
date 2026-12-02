# v0.4.4: sources in the console, and the portable seams (design)

**Status, 2026-12-02.** Quinn answered §8's nine questions as recommended (question 4 through v0.4.6's §5 Q3); each
answer is recorded under its question. No decision changed.

**Changed 2026-12-02, later the same day; this paragraph governs where the text below differs.** Quinn answered the question
of which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in), which the text below treats as
waiting for signatures. Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." So no build task waits for Draft A or Draft C to be signed: v0.4.4's login panel (T9a,
T9b step 2) and release, v0.4.3's T16 and the M-03 plan, and T10c are built and merged on Quinn's rulings, and both
drafts are written and signed in the pre-pilot pass. Where the text below says a task or the release "waits for Draft A"
or "waits for Draft C", it no longer does; D12, the task table, the waves and §8 Q9 carry a dated line beside each such
place. The task table also holds T10a and T10b "only after Draft A is signed"; T10a and T10b are Mac work, so the answer
("the Mac work") covers them, and they no longer wait either.

**Review status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-v044-review.md`. Re-review:
`docs/reports/2026-12-01-v044-re-review.md`, verdict PASS; open items applied as worded after the re-review; not
reviewed again. Written against `d550ea45`; `origin/main` is now `64e6b302`.

**Status.** Draft r2, then the re-review's open items. Written 2026-12-01 by `planner` on branch
`docs/v044-sources-in-the-console`, cut from `origin/main` at `d550ea45`, and revised after review r1 and a code
fact-check of the same day. "Review r1: what was done" and "Re-review: what was done" say what was done with each
finding, and the questions that are Quinn's come last. The plan comes next.
**Size: Contract.** It changes credentials (`app/src/credentials.rs`, `engine/src/wincred.rs`), `app/src/account.rs`,
`engine/src/entitle.rs` (the gate's app-data seam), and the bytes of a new vault's config (M-21). Roadmap 5.10 says the
same (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1262-1263`).
**What it builds.** Roadmap 5.10's seven pieces (`:1252-1260`), which this document does not restate. 5.4's slice 1
(`:1056`) and its portable rule (`:1075-1080`) apply.
**Authority.** `VISION.md`; the cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`); the relay spec, C5, signed
(`docs/specs/2026-09-17-c5-relay-fetch-design.md`); the roadmap and its rulings 1-51 (`:62-225`). Quinn's words are quoted
from the private ledger (`.superpowers/sdd/2026-11-21-v04x-roadmap/progress.md`, gitignored) by row.
**Drafts read and relied on, none signed yet.** Draft A, the Mac (`2026-12-01-amendment-draft-a-mac.md`, worktree
`draft-a`); B2, the v0.4.2 privacy bump (`2026-12-01-v042-privacy-bump-b2-design.md`, worktree `v042-b2-spec`); C1, terms
re-acceptance (`2026-12-01-v042-terms-reacceptance-design.md`, worktree `v042-c1-spec`). Drafts C, D and E are rows in the
roadmap's 5.6 table (`:1132-1138`); D's own draft is in worktree `draft-d`.
**Citations.** `path:line` is as read in this worktree at `d550ea45`. `origin/main` has since moved to `64e6b302`, so
the plan re-cites every line against the base it is cut from. The re-review names v0.4.2's moves: the console list
holds 73 commands (`ui_shell.rs:300`), Settings' source-issue rows gain a `since` line (`sources.js`, `issueRowHtml`),
and `surface.rs`'s `issues_panel` is edited. None of them changes a decision. Draft A has applied its own re-review
since this spec's r2, so its line numbers here are its r2's; D4.2 quotes its C3 as it reads now. A claim I could not
confirm is marked `unverified`, and §7 lists each one with the check that settles it.

## 1. What a student gets

- **Settings → Sources lists every homework site Knowlu can read.** Each row shows whether it is connected on this computer
  and whether it is working. Today the section has rows only for Blackboard, Google and school email
  (`app/static/js/carried/sources.js:62-64`, `:388-397`). zyBooks and VHL have no row anywhere after setup.
- **"Sign in again"** on a site's row takes a new username and password. Knowlu saves them where this vault's settings file
  says that site's login lives, then checks them against the site at once, then reads the site at the next run. Today a
  changed zyBooks or VHL password can only be fixed by making a new vault: the one command that saves a login,
  `store_credentials`, is registered only in the setup window's list (`app/src/main.rs:181`), and the console's list does
  not have it (`:270`).
- **"Add a source"** connects a site that was skipped at setup. Today that also needs a new vault.
- **A site that stops letting Knowlu in says so.** Today the only trace is a warning line in the run's log:
  `zybooks: session invalid (...); nothing changed` (`engine/src/coursework.rs:1092`, `:1099`) or
  `zybooks: fetch failed (...)` (`:1081-1084`). VISION asks that "a source that breaks later fails visibly"
  (`VISION.md:99-100`) and that "Failures are visible; silence is never ambiguous" (`:183`). After v0.4.4 it is a
  heads-up. Settings → Sources shows it on the site's row and in its issues list (`sources.js:388-397`), and the
  shell's Status list names it and turns its dot red (`app/static/js/shell.js:120-143`). No other page draws these
  items: the Status section leaves them to Sources (`app/static/js/carried/status.js:10`), and Home's aside draws only
  "good to know" (`app/static/js/pages/home_aside.js:91`), which leaves them out (`engine/src/surface.rs:1767-1770`).
- **A class page lists the sites its work comes from** (F-18).
- **Nothing a student can see changes on Windows because of the Mac seams.** They let the app compile on macOS. No Mac
  build is offered to students before v0.4.23 (Draft A §5).

## 2. Decisions

Each decision is numbered so the review can cite it. Each one gives what is decided, why, and what I recommend. Any
decision that needs Quinn's word is repeated in §8.

### D1. One site table, in the engine

**Decided.** A new engine module, `engine/src/sites.rs`, holds one static table with one row per site. The app imports it
(the app already depends on the engine), so both binaries read the same rows. It is the table the relay's compiled-in
host list becomes: the relay spec's `knowlu_engine::relay::PORTAL_SOURCES {name, hosts}` (C5-D2,
`docs/specs/2026-09-17-c5-relay-fetch-design.md:224-275`) becomes a view of these rows when v0.4.10's re-cut builds it
(roadmap 5.16, `:1500-1531`). Draft E records that re-cut.
**Why in the engine and not the app.** Most of the places that name a site are engine code (the table below). `tauri`
never enters the engine (`engine/tests/dependency_boundary.rs`), and the app can import from the engine but not the
other way round.
**Why not in the vault's config.** A row says which hosts may receive a password. That is a privacy claim (the relay spec,
`:262-268`), so it ships in a signed release and is never something a vault can edit. Constraint 16 (`:510-576`) says a new site's
hosts and login panel still cost a release, and so does the relay spec (`:507-509`).

**A row's fields.** Two rows ship, filled with today's values.

| Field | zyBooks row | VHL row | Who reads it |
|---|---|---|---|
| `id` | `zybooks` | `vhl` | Everything in D1.2. It is the one string every other name derives from |
| `name` | zyBooks | VHL | Settings, the class page, the heads-up's sentence |
| `logo` | `logos/zybooks.svg` | `logos/vhl.svg` | Settings (the wizard uses the same files, `app/static/js/wizard.js:81-82`) |
| `hosts` | `*.zybooks.com`, the relay's own pattern (C5 §3, `c5-relay-fetch-design.md:229-232`). Every zyBooks request goes to `zyserver.zybooks.com` (`engine/src/zybooks.rs:34-35`); `learn.zybooks.com` appears only as the Origin and Referer headers (`:615-616`) | `www.vhlcentral.com`, `m3a.vhlcentral.com`, the relay's row. `www` is the default base (`coursework.rs:795`, `:1096`, `:1664`), where the password is posted (`engine/src/vhl.rs:615`). `m3a` is where the page's own dashboard link points (`vhl.rs:616-617`); no password goes there | `engine/tests/site_table.rs` (D2) and the VHL base check (D2.1) now; the relay's allow-list later |
| `login` | a username field labelled "zyBooks email" and a password field (`wizard.js:81`) | "VHL email" and a password (`wizard.js:82`) | The Settings login panel (D3); the password-field guard (D3.6). `None` for a row with no login of its own |
| `reader` | the zyBooks reader | the VHL reader | `coursework` and `coursework-discover` (D1.4). `None` for a row read only by a later route |
| `mapping_field` | `courses` | `sections` | `write_mapping` (`coursework.rs:1462-1463`), Add a source (D4), the class page (D6) |
| `redact_allow` | the five keys of `REDACT_ALLOW_ZYBOOKS` | the three of `REDACT_ALLOW_VHL` | `redact` (`coursework.rs:846-851`) |
| `config_defaults` | the `categories`, `effort` and `importance` lines, byte for byte as `app/src/scaffold.rs:578-580` writes them | `importance: 3` (`scaffold.rs:598`) | The one block writer (D1.3) |
| `ignore_seed` | `HowToUseZyBooks2` (seeded by `create_vault_in`, `app/src/onboarding.rs:688-693`; written by `scaffold.rs:568-575`, as `ignore: []` when empty) | none, and VHL's block has no `ignore:` line | The block writer, for setup and for Add |
| `always_stepped` | yes | yes | The run record (D1.2, last row) |
| `feed_owns_notes` | yes | yes | The test that holds mail reconcile's list of feeds to the table (D1.2) |
| `routes` | empty | empty | Roadmap 5.3 part B, "Data in the site table: what a route carries for a site", with the table in v0.4.4 and rows filled by each wave (`:941`); v0.4.5's failed-route report (part G, `:958-989`) |

`routes` is declared now with its shape (a route's name and its cover) and left empty for both rows, so v0.4.5 adds rows
and routes without reshaping the table. The plan writes the type; it is short and has no behaviour.

**D1.1 What must stay byte-identical.** The table changes where a name comes from, never the name. There are two kinds
of string, and T1 (§6) pins every one of them, for both rows, before any code moves.

*Produced from `id` after v0.4.4.* Each must equal what today's code produces.

| String | Today | Where |
|---|---|---|
| Config key | `coursework.zybooks`, `coursework.vhl` | `scaffold.rs:563`, `:597`; read at `coursework.rs:1073-1077` |
| Credential target suffix, where one is derived (setup, and Add with no block, D4.1) | `knowlu/<profile_id>/zybooks`, `.../vhl` | `app/src/credentials.rs:17` |
| Run-record step name | `zybooks`, `vhl`, then `sync` | `coursework.rs:1979`, `:1992`; pinned at `:3654` |
| The run's own warning prefix | `"zybooks: "`, `"vhl: "` | `coursework.rs:1084`, `:1092`, `:1099`, `:1728`, `:1732`; matched at `:1985` |
| Name on the wire to `ingest-coursework` | `{"name":"zybooks",...}`, `{"name":"vhl",...}` | `coursework.rs:945-961`; matched by the cloud parser, `cloud/supabase/functions/ingest-coursework/handler.ts:140-171` |
| `coursework-discover`'s JSON keys and error prefixes | `zybooks`, `vhl`, `errors`; `"zybooks: ..."` | `coursework.rs:1647`, `:1669`, `:1673` |

*Written by the readers, and only checked against `id`.* These are not produced from the table, and cannot be without
touching the readers, which D14 leaves alone. The device's parsers write them (`zybooks.rs:294`, `:310`, `:396`;
`vhl.rs:257`, `:277`, `:326`), and so does the cloud's (`ingest-coursework/parse_zybooks.ts:195`,
`parse_vhl.ts:146`). The table test (D2) pins that each reader row's `id` equals its parser's `created_by` literal
and uid prefix, the way mail reconcile's test already reads `zybooks.rs` and `vhl.rs` for theirs
(`engine/src/mailreconcile/rules.rs:1440-1442`).

| String | Today | Where |
|---|---|---|
| uid prefix on an item | `zybooks:`, `vhl:` | written as above; counted per step at `coursework.rs:1980-1982` |
| `created_by`, and the item's actor built from it | `zybooks` → `agent:coursework.zybooks` | written as above; the actor at `coursework.rs:419-426` |

Unchanged and not tied to a site: the mapping-card actor `agent:knowlu.coursework` (`MAP_ACTOR`, `coursework.rs:1025`),
which is one actor for every site; and `coursework-discover`'s two flags (D1.4).

**D1.2 Every place that names the two sites, and how it reads the table.** The research found five lists. Reading the
code, there are more; every one is here.

| Place | Today | After v0.4.4 |
|---|---|---|
| The cloud fetch loop | `for name in ["zybooks", "vhl"]` (`coursework.rs:1073`), and a `match name` that picks the reader (`:1089-1103`) | Loops the rows that have a `reader`. The reader is chosen by the row's `reader` field in one function (D1.4) |
| The local fetch defaults | `[("zybooks", &fetch_zybooks), ("vhl", &fetch_vhl)]` (`coursework.rs:1703-1704`, `:1879`) | Built from the same rows |
| Redaction | `match source` over two consts (`coursework.rs:846-851`) | The row's `redact_allow`. The two consts stay as the rows' values, so their tests still read them |
| The cloud request | One literal object per site (`coursework.rs:945-961`) | The row's `id` as `name`; the per-reader payload key (`books`, `html`) stays with its reader |
| Completions | One arm per fetched source (`coursework.rs:930-937`) | Unchanged in v0.4.4: the arms are per reader, not per site, and D1.4 keeps the readers a closed set |
| `write_mapping` | `match source { "zybooks" => ..., "vhl" => ..., other => Err }` (`coursework.rs:1462-1465`) | The row's `id` and `mapping_field`. An unknown id stays an error with the same text |
| Discovery | Two hand-written blocks (`coursework.rs:1632-1671`) | One loop over the rows that have a `reader`, keyed by `id`. Output bytes unchanged for both rows |
| The run steps | `for source in ["zybooks", "vhl"]` (`coursework.rs:1979`) | Every row with `always_stepped`, then every other row whose config block is enabled. Both of today's rows have `always_stepped`, so every existing vault's run records keep exactly today's steps, including vaults with no coursework at all |
| Mail reconcile | `FEEDS: [&str; 3] = ["blackboard", "zybooks", "vhl"]` (`engine/src/mailreconcile/rules.rs:87`) | The const stays, with its type. Its values are the `created_by` values the parsers write (D1.1), not anything the table produces, and five tests iterate it or pin it (`rules.rs:1334`, `:1349`, `:1368`, `:1414`, `:1432-1442`). One new test pins that `FEEDS` is `blackboard` followed by every row with `feed_owns_notes`, in table order, so the two cannot drift. Blackboard is not a table row in v0.4.4; it joins when its wave fills its row (5.3 B) |
| A new vault's config | Two `if` arms (`app/src/scaffold.rs:558-613`) | One block writer in the engine, `sites::config_block(row, target, ignore, mappings)`, used by the scaffold and by Add a source (D4), so both write identical bytes. It quotes exactly as `scaffold::yaml_scalar` does (`scaffold.rs:484-489`); D1.3 says why that is not a second emitter |
| Setup's reading of discovery's answer | `rows_from_discovery` reads the keys `zybooks` and `vhl` (`app/src/onboarding.rs:32-59`); `errors_from_discovery` reads `errors` (`:63-69`) | Unchanged: setup (D1.5). D3.5's check reuses both and keeps the rows whose `source` is the row's `id` |
| Completion evidence wording | A zyBooks sentence, a VHL sentence and a general one (`engine/src/completion.rs:82-91`) | Unchanged: the figures come per reader (D1.4). A later site gets the general sentence until its wave words its own |
| VHL's sign-in host | `base_url` from the vault's config, default `https://www.vhlcentral.com` (`coursework.rs:795`, `:1096`, `:1664`), compared with nothing | Checked against the row's `hosts` before any request (D2.1) |
| Saving a login at setup | `["zybooks", "vhl"].contains(&source)` (`onboarding.rs:1001`) | "Is `source` a row with a `login`?" Same error text for anything else |
| Moving logins when the vault path changes | `for source in ["zybooks", "vhl"]` (`onboarding.rs:1028`) | Every row with a `login` |
| Setup's discovery call | `--zybooks-target`, `--vhl-target` (`onboarding.rs:74-85`) | Unchanged (D1.4) |
| Delete my data | `for source in ["zybooks", "vhl"]` (`app/src/account.rs:1762`) | Every row with a `login`, at the derived target and at the target the vault's config names (D11) |
| The setup wizard | Two hard-coded login panels (`wizard.js:81-82`) and a plan with `zybooks`/`vhl` flags (`onboarding.rs:466-467`, `:489`; `scaffold.rs:226-227`, `:236`) | Unchanged until v0.5.0 replaces setup (D1.5) |
| The cloud parser | One parser per site (`handler.ts:140-171`) | Unchanged. A parser is per reader, and the readers are a closed set (D1.4) |
| The password-field guards | Exactly two ids, both in `wizard.js` (`app/tests/ui_wizard.rs:500-516`; `app/tests/ui_shell.rs:809-824`) | D3.6 |

**D1.3 One block writer.** Setup and Add a source write a `coursework.<id>` block through one function, so a site added
later is byte-for-byte the block it would have had at setup. The function's output for both rows, with and without
mappings, is pinned against today's `ingest_yaml` before the scaffold is moved onto it (T1).

**Its quoting is a port, byte-pinned, not a second emitter.** `config_block` quotes each scalar as
`scaffold::yaml_scalar` does today: always single quotes, with a control character refused (`scaffold.rs:484-489`). It
does not use `write::to_literal`, which `write_mapping` uses for the entries it adds to the same file
(`coursework.rs:1479-1483`), because `to_literal` quotes differently and would change a new vault's bytes. A new vault
already holds both styles once its first mapping card is answered (`coursework.rs:4557-4560`), so Add brings in no new
mix. `config_block` writes a config block's own lines and nothing else. `yamlemit` stays the one YAML emitter.

**D1.4 The two readers stay a closed set.** zyBooks and VHL are read by code that signs in from this computer
(`engine/src/zybooks.rs`, `engine/src/vhl.rs`). Quinn ruled that the relay comes first and that the sign-in readers are
built on it: ledger row 08:59, round 7 (3), "readers (review I12): "Relay first (Recommended)" = the relay ships before
the second wave of sites; sign-in readers are built on it". Constraint 16 says the same (`:510-576`). So no third
password reader of this kind is ever written. The relay (C5, v0.4.10) is built to take over these two. Whether it
deletes them, or keeps them as a fallback, is the re-cut's call. The `reader` field therefore names one of
two readers. The table test (D2) pins that exactly the rows `zybooks` and `vhl` have one, so a third fails the build on
purpose. For the same reason, `coursework-discover` keeps its two flags (`engine/src/main.rs:111-146`; documented in
`docs/reference/engine-commands.md:81-84`). Its command line is a contract the wizard uses, and it goes away with the
readers.

**D1.5 The wizard is not rebuilt.** It keeps its two panels and its plan's two flags. v0.5.0 replaces setup (rulings 1,
5, 7 and 27; Draft C). Rebuilding the wizard now would be done twice, and its two login fields are pinned by the guard
tests (D3.6). One adapter in the scaffold turns the plan's flags into table rows. A test pins that every site the wizard
offers is a table row with a login. The wizard is one of several places where a name still selects a site, which
constraint 9 (`:510-576`) forbids. Each of them exists because the two readers are a closed set (D1.4). §8 Q5 lists
them all, so the exception is approved whole.

### D2. Reading 3: is adding a site by a row Contract?

Reading 3 asks the question and leaves it to this spec (`:2451-2452`): "Adding a site through v0.4.4's table, with no new
credential code, may not be Contract. v0.4.4's spec rules it; until then every sign-in site is sized Contract."

**Ruled here.**
1. **Contract:** a change that adds a row with a `login`, changes a row's `login`, or adds or changes a host on a row that
   has a `login`. The test below fails on each of these, so the diff shows it. The reason is that the table is the list
   of hosts a password may be sent to, and from v0.4.4 the code holds VHL's sign-in to it at run time (D2.1). The relay
   spec calls that list the one privacy claim that does not rest on our servers (`:262-268`). CLAUDE.md sizes anything
   that touches credentials or the privacy page as Contract.
2. **Contract:** a row or route that keeps a sign-in (cookies or a session on this computer), whatever the row's `login`
   says. That is a credential too. It is the kind of thing v0.4.13 and the relay do.
3. **Lane:** a row with no `login` whose routes keep nothing; and adding or changing a route or a route's cover on any row,
   as long as its hosts and login do not change **and it sends off the device no kind of data that the privacy page does
   not already name for that row's kind of site**. Otherwise it is Contract. A new route on a login row can read a new
   kind of data, grades for example, with the same hosts and the same login; sending that to the server touches the
   privacy page, which CLAUDE.md sizes as Contract.
4. A row is never sized below Lane. It changes what students see and what Knowlu reads.

So v0.4.11's sign-in sites stay Contract, each one, as the roadmap's section 4 row already assumes (`:609`, `:616`).
Rows from the school-route wave are Lane unless they keep a sign-in.

**The test that holds the line: `engine/tests/site_table.rs`, new.** It pins:
- each row with a `login`: its `id`, its exact `hosts` list and its login fields, as a literal list in the test. The
  hosts are the relay's two rows exactly (`c5-relay-fetch-design.md:229-232`);
- the host pattern grammar: an exact host, or `*.` followed by a domain with at least two labels. It never accepts a
  bare `*`, a scheme, a path or a port. These are the relay spec's own rules (`:224-275`), so the relay's
  `relay_allowlist.rs` (`:270-275`) can be this test when the relay is built. Its matching cases are the relay's too:
  `*.zybooks.com` matches `zyserver.zybooks.com` and `learn.zybooks.com`, and refuses `zybooks.com.evil.example`,
  `evilzybooks.com` and `notzybooks.com` (`:273-274`);
- each `id` is lowercase ASCII letters and digits, unique, and never `session` (D3.3 says why), so every derived name
  in D1.1 is legal and no row can derive the session target;
- the rows with a `reader` are exactly `zybooks` and `vhl` (D1.4);
- each reader row's `id` equals its parser's `created_by` literal and uid prefix (D1.1);
- every host the readers send a request to, as written in code, matches a pattern of its row: zyBooks' `SIGNIN_URL`
  and `BASE` (`zybooks.rs:34-35`), and VHL's default base (`coursework.rs:795`, `:1096`, `:1664`). VHL's dashboard
  link comes from the page itself (`vhl.rs:616-617`), so it is not in code to check. The relay spec's Q3 (`:615`)
  leaves VHL's host row open, and so does this test;
- every site the setup wizard offers is a row with a `login` (D1.5).

**D2.1 The hosts bind where a password goes, at run time.** VHL posts the password to `{base}/user_session`
(`vhl.rs:615`), and `base` is the vault config's `coursework.vhl.base_url` when it is set (`coursework.rs:795`,
`:1096`, `:1664`). Today nothing compares it with anything, so a config line `base_url: https://anything.example`
would send the VHL password there with no table edit and no review. So from v0.4.4:
- before any request, and before the credential is read, the run's two paths and discovery check `base_url` against
  the row's `hosts`, by the relay's own rule for one URL: it parses, the scheme is `https`, the port is absent or 443,
  there is no userinfo, the host is not an IP literal and is plain ASCII, and the lowercased host matches a pattern
  (`c5-relay-fetch-design.md:239-247`);
- a `base_url` that fails is refused. The run's warning is `vhl: base_url host not allowed; nothing changed`, and
  discovery's error is `vhl: base_url host not allowed`. No request is made. For the sign-in signal it is a failure,
  not a login problem (D5.3);
- the check lives in `coursework.rs`, beside the three calls, as one `sites` function. `vhl.rs` is not touched.

No config the app writes has a `base_url` (`scaffold.rs:558-613`), so no student's vault changes behaviour. The check
covers the one host a password is posted to, and `ureq`'s own rule keeps the password from following a redirect off
it. The reader posts through `ureq` 3.4.0 (`engine/Cargo.toml:51`) with a default agent (`vhl.rs:391-395`), and
`ureq` never re-sends a POST body on a redirect:
- a 307 or 308 reply raises `RedirectFailed` (`ureq-3.4.0/src/error.rs:41-46`; `run.rs:592-607`;
  `ureq-proto-0.6.1/src/client/redirect.rs:51-54`), which the reader reports as `Failed` (`vhl.rs:607`, `:615`);
- a 301, 302 or 303 reply becomes a GET, and the body is removed before it is sent (`redirect.rs:61-69`;
  `run.rs:86-92`).

§4 tests the 307 case. The relay checks every hop's host as well (C5 §3, `:239`). zyBooks needs no run-time check: its
hosts are constants in code (`zybooks.rs:34-35`), which the table test already holds.

**Recommend** that Quinn add `engine/tests/site_table.rs` to CLAUDE.md's contract list. The module `sites.rs` stays
off it, because a Lane row has to be editable without `contract-engineer`. Then the Contract triggers in 1 above can
only be crossed by changing a contract-list file, which is how this repository already enforces its other
contracts. §8 Q1.

### D3. "Sign in again"

**D3.1 A new console command.** `source_sign_in(id, user, secret)` lives in a new module, `app/src/sources.rs`, beside the
other commands this spec adds. It goes in the console's `generate_handler!` list (`app/src/main.rs:270`). `store_credentials`
stays in the setup window's list (`:181`) and is not moved, because it does the wrong thing after setup: it derives the
target from the vault's path (`onboarding.rs:1002`). That is correct before the vault exists (`:996-997`) and wrong
afterwards, since the vault's config may name another target.

All three new commands are `#[tauri::command(async)]`. `source_sign_in` and `add_source` run a vendor sign-in through
discovery (D3.5), which is why setup's `discover_coursework` is async (`onboarding.rs:91-95`), and `sources_status`
reads the credential store and the vault.

Two tests read the lists. `app/tests/ui_shell.rs:296-300` pins both lists' lengths (30 in the setup list) and checks that every command a page sends is in its window's list (`:302-308`). `app/tests/handler_lists.rs`
finds each list by a command it holds (`:24-29`, `:42-43`) and pins named commands into one list and out of the other
(`:33-127`). v0.4.4 adds three console commands (`source_sign_in`, `add_source`, `sources_status`). T7 raises the
console count by three, over whatever v0.4.3's T12 left it at, and adds one `handler_lists.rs` test: the three are in
the console list and not in the setup list.

**D3.2 The target comes from the vault, never from a formula.** The command reads `coursework.<id>.credential_target`
through the engine's own config loader (`load_coursework_config`, as `coursework.rs:1610` uses it). It writes there.
- If the config has no `coursework.<id>` block, the command refuses with a named reply, and the row offers Add (D4).
- If the block's target is empty, the command refuses.
- It never derives a target with `target_for` or `profiles::id_for`.

This keeps 5.10's rule that the engine reads whatever target the vault names (`:1269`). The one login that is read is the
one that is written.

**D3.3 Only a Knowlu login target, never anything else.** A config can be copied, restored or hand-edited, so it can
name any entry in Credential Manager: `git:https://github.com`, another app's login, or the account's own session.
Overwriting one of those is as bad as deleting it, and D11 already refuses to delete one. So one guard covers every
write and every delete of a target the config names. It is stated here once:

> A target the config names is used only when it has exactly three `/`-separated parts; the first is `knowlu`; the
> second passes `account::is_profile_id` (`app/src/account.rs:1120-1124`); the third is the `id` of the block it was
> read from; and it is not the vault's `session_credential_target` (`scaffold.rs:678-686`). Anything else is refused
> with a reply that names the reason, and nothing is written or deleted.

- It is one pure function, `credentials::is_own_login_target(target, id, session_target)`, in `app/src/credentials.rs`
  beside `target_for`, which writes the same shape (`credentials.rs:17`). That file is on the contract list, so the
  guard changes only through `contract-engineer`.
- Sign in again (D3.2), Add on an existing block (D4.1) and Delete my data's config-named deletes (D11) all call it.
- It is a check, not a derivation. The target written is still the one the config names (D3.2).
- It refuses no vault the app made: every app-made config names `knowlu/<profile_id>/<id>` (`scaffold.rs:562`, `:596`,
  the only writer). A restored vault's config names another profile's id, which still passes. That case is D11's.
- The table test makes sure no row id is `session` (D2), so the third part can never name the session.

**D3.4 The secret.** The command writes through the credential interface (D7), with the site username as the user. The
secret is never returned, never logged and never put in an error message. Those are the rules `credentials.rs:4-6` and
`onboarding.rs:998` already state.

**D3.5 A check at once, which never writes.** After saving, the command runs the engine's `coursework-discover` with only
this site's flag, `--<id>-target <target>`. It starts the engine the way setup does (`onboarding.rs:94`, through
`scheduler::engine_exe()`). Discovery is read-only and always exits 0 (`docs/reference/engine-commands.md:81-84`). With no
`--vault`, the other site's target is empty and that site is skipped (`coursework.rs:1638`, `:1657`).
- The reply is either "the site let Knowlu in and shows N books" or the site's own error line, which starts `"<id>: "`
  (`:1647`, `:1669`). The command reads discovery's answer with setup's own readers, `errors_from_discovery` and
  `rows_from_discovery` (`onboarding.rs:32-69`), keeping the rows whose `source` is the row's `id`.
- This is setup's own step, reused. That is the principle for the new term in the controller's record of ruling 18
  (ledger 08:44, round 4 (3)), "reuse onboarding's source steps in the app, never a new vault". It is unsigned until
  Draft D is: Quinn's own words in that row were "Approve all five (Recommended)" (Draft D §1, row 18).
- The check does not close the heads-up. Only the next coursework run does (D5). Then one writer owns the signal. A check
  that only signs in and lists books can pass while the real read still fails. This differs from the signed relay
  spec, where saving the login closes the item; D5.2 lists that difference with the others.

**D3.6 One password field in Settings, and the two guards.** `carried/sources.js` builds one login panel with one username
input and one password input, each with a fixed id (for example `src-login-pass`). Each site's labels are filled in from
its row's `login`. No script ever builds a password field any other way. Two tests guard this today:
- `the_page_has_no_lms_credential_field_anywhere` allows password fields only in `js/wizard.js`, with ids `wiz-zy-pass` and
  `wiz-vhl-pass` (`app/tests/ui_shell.rs:809-824`);
- `the_wizard_has_its_two_password_fields` counts exactly two in the wizard (`app/tests/ui_wizard.rs:500-516`).

v0.4.4 widens the first test's allow-list by one: `src-login-pass`, in `js/carried/sources.js` only. The second test does
not change. Both still forbid a password field built any other way, and neither allows a school password.

**Where the panel says the login is kept.** The wizard's line is "Stored in Windows Credential Manager on this machine
— never in the vault, never in a backup, and never sent to us" (`wizard.js:80`). Settings' panel says the same with the
store named as B2 names it (B2 D5): *Stored in your operating system's credential store on this computer — never in the
vault, never in a backup, and never sent to us.* `console-ui` words it from that; Quinn reads it. The wizard's own line
stays as it is (D9.2 says why).

**The owed lock.** While the privacy update is owed, Knowlu starts nothing new, and every control marked `data-start`
must carry `KnowluKit.owed()` and `KnowluKit.owedHtml(...)` (`app/tests/ui_account_privacy.rs:295-310`, `:317-344`).
Blackboard's Connect and Sign in again already do (`sources.js:61-64`). Sign in again, Add and the panel's Save each
save a login and start a vendor sign-in, so each is a start control: marked `data-start`, with the owed lock. The
existing tests then cover them, and a page check (§4) makes sure they carry the mark.

The roadmap's draft C names both tests among the signed texts it changes (`:1136`: "the two tests that allow exactly two
password fields"). So this widening rests on Draft C. That is the part of v0.4.4 that waits for Draft C's signature
(D12; §8 Q3). *(Changed 2026-12-02: it does not wait; see the status paragraph above.)* What Settings asks for is still a coursework login (`site/privacy.html:65`). The change is that it can be
asked for in a second place.

### D4. "Add a source"

**D4.1 What it does.** A site with a `login` whose block is missing from the vault's config shows **Add** in Settings →
Sources. Add opens the same login panel (D3.6). On save, the console command `add_source(id, user, secret)`
(`app/src/sources.rs`, console list) first looks for the site's block. If the config already has one, Add writes no
config and does exactly what Sign in again does (D3), saving to the target that block names and only if that target
passes D3.3's guard. A double click can never write a second block, and Add never saves a login anywhere a block does
not point. Otherwise, and only while this vault is signed in to its account (D4.5), it does three things, in this
order:
1. **Saves the login** through the credential interface. The target is `knowlu/<profile_id>/<id>`. The profile id is the
   console's own, from `account::profile_id_or_derived` (`account.rs:1133-1135`), which is already public. That is the same
   shape setup writes (`scaffold.rs:562`, `:596`), so a new vault and a site added later look the same.
2. **Inserts the config block** through a new engine library function beside `write_mapping`, called here
   `add_source_block(vault, id, target)`. It returns whether it wrote.
3. **Runs D3.5's check** and replies with its result.

The login is saved before the block is written, so a block in the config always means its login was saved at least once.
If step 2 fails, a login is left with no block. That is harmless: a second Add overwrites it, and Delete my data removes
it (D11).

**D4.2 How the block is written: one inserted run of lines.** `add_source_block` reuses `write_mapping`'s line helpers
(`find_key`, `block_end`, `child_indent`; `coursework.rs:1394-1430`, used at `:1470-1477`) and reads and writes through
`pystr::read_text` / `write_text`, as `write_mapping` does (`:1457-1459`, `:1466-1468`).
- **Where.** With a `coursework:` block in the file, the new `<id>:` block goes directly after that block's last
  structural line, at its children's indent (`child_indent`). `block_end` (`:1413-1420`) counts trailing blank and comment
  lines as part of the block, so the insertion point is the last line that is not filler, not `block_end` itself. A
  comment that introduces the next top-level key then stays above that key.
- **A `coursework: {}` line** is replaced in place by `coursework:`, the one line `add_source_block` may rewrite. This is
  `write_mapping`'s own rule for `courses: {}` (`:1491-1495`). Any other value on the `coursework:` line is refused,
  and nothing is written.
- **No `coursework:` block.** The file gains, at its end: a blank line, the two comment lines a new vault gets,
  `coursework:`, and the block. If the file does not end with a newline, one is added first, so no existing line is
  joined to a new one. The comment lines are today's wording until D9.2 lands, and D9.2's after that.
- **What the block holds.** It is `sites::config_block`'s output (D1.3), in the scaffold's own order
  (`scaffold.rs:563-612`):
  - for zyBooks: `enabled: true`, `credential_target: '<target>'`, `ignore:` with the row's `ignore_seed`, the
    `categories`, `effort` and `importance` lines, then `courses: {}`;
  - for VHL: `enabled: true`, `credential_target`, `importance: 3`, then `sections: {}`.

  These are the bytes setup writes for that site with nothing mapped and nothing declined.
- **Every line outside the inserted lines keeps its text.** `write_mapping`'s test of that rule
  (`every_byte_outside_the_inserted_lines_is_unchanged`, `coursework.rs:4520-4554`) gets a twin for Add.
- **Line endings.** `write_text` writes the whole file in the system's ending (`engine/src/pystr.rs:88-97`). On Windows, a
  file that is all CRLF keeps every byte outside the inserted lines. That is every config the app made, because the
  scaffold writes through `write_text` too (`scaffold.rs:727-730`, `:752`). A hand-saved LF file on Windows comes back
  CRLF throughout, exactly as `write_mapping` already does to it on the first mapping card. Draft A's C3 makes this the
  rule on both systems: "Each note, config file and journal or ledger line Knowlu writes takes the line ending of the
  system that writes it: CRLF on Windows, LF on a Mac." Its "Whole and in place" note places Add under that sentence,
  as a file written whole through `write_text`. So Add keeps the crate's one discipline and does not detect each file's
  ending. The test pins both cases.

**D4.3 Not journaled, and not a byte-format change.** `config/` is not a note folder (`engine/src/ids.rs:23-24`).
- So nothing in it syncs: `sync.rs:664-665` drops records about paths outside the note folders.
- No config write is journaled today: not `write_mapping`, not the scaffold, not `restore_capability_url`
  (`scaffold.rs:629-651`).
- CLAUDE.md's journal-first rule is for notes.

Add writes nothing a vault set up with that site does not already hold, in exactly that shape. So I rule it is not a
vault byte-format change, and it needs no migration. Existing vaults are never rewritten. A vault is touched only when its
student presses Add, and then only by the inserted lines.

**D4.4 Never while a run is using the file.** The coursework step writes this same file (`write_mapping`, through
`apply_map_cards`, before each fetch, `coursework.rs:1920`). `add_source` therefore holds the scheduler's `running` flag
across its config write (`app/src/scheduler.rs:58`, `:86-88`).
- **How.** It copies the drop guard `updates::hold_for_install` uses (`app/src/updates.rs:110-124`): take the flag only if
  it is free, and release it when the guard drops, on every path. `updates.rs` is on the contract list, so the pattern is
  copied into `sources.rs` and that file is not edited.
- **Why not `vault_io`.** It does not cover a slot's child processes (`app/src/state.rs:70-76`), and the coursework step is
  one.
- **A slot in flight** makes Add answer "Knowlu is reading your sources; try again in a minute" and write nothing.
- **A slot that comes due during Add's hold is not lost.** The tick skips it while `running` is held, without counting an
  attempt (`scheduler.rs:1200-1205`), and tries again 60 seconds later (`:1226`).
- The hold covers the config write only, not D3.5's check, which writes nothing.
- Config never syncs (D4.3), so another computer cannot race it.

**D4.5 Mapping happens the way it does today.** Add maps no classes. On the next run the site's unmapped books or sections
become the mapping cards the deck already files (`propose_map_cards`, `coursework.rs:1127`, called at `:1117`;
`write_map_card`, `:1205`). The student answers those, and the run after that writes the mappings (`write_mapping`). The
site's items arrive once a mapping exists. Add's reply says so.

Cards come only from the account's path (`collect_cloud`). A vault that cannot reach its account takes the local path,
which logs `zybook <code> not in config; skipped` and files no card (`coursework.rs:742`). That is not only a vault with
no account: a signed-out vault takes it too, because `cloudmodel::resolve` needs a readable session
(`engine/src/cloudmodel.rs:164-167`), while the gate reads only the entitlement cache and can still let the run through.
An Add there would leave a block that never maps, and a WARN step on every run.

**So Add refuses while the vault is signed out,** and writes nothing. Its reply: "Sign in to Knowlu first, then add
<name>." "Signed out" is the same test the run makes, `cloudmodel::resolve(vault)` succeeding, so the page and the run
cannot disagree. Sign in again does not refuse: a site already in the config still reads its mapped classes on the
local path.

**D4.6 What Add does not cover.** The inventory's F-26 also lists the school's calendar feed and a calendar link after
setup. Neither is a site-table row: both live in the account (`site/privacy.html:82`), and setup reaches the feed through
the school's sign-in window (`lms_link`, registered only in the setup list, `main.rs:181`). The syllabus spec's choice
11(a) keeps those commands out of the console (`docs/specs/2026-10-05-syllabus-class-times-design.md:1156`). Draft D, if
signed, lifts that at v0.4.6 (`:1137`; Draft D S1). So the two halves leave v0.4.4, for two different releases:
- **The school's feed moves to v0.4.6.** Its spec builds "Link your school calendar again", the console command
  `relink_school_calendar`, in Settings → Sources after v0.4.4's rows (`2026-12-01-new-semester-core-design.md`, D5.1
  step 5, worktree `v046-spec`). A new term may need the feed (its T-07).
- **A personal calendar link after setup moves to v0.4.8,** the Calendar release ("add your own things", roadmap
  `:613`). v0.4.6 does not take it: no term needs it, and v0.4.6's deadline is fixed (its §5 Q3). The core is planned
  ahead of the Calendar's releases (`:637-641`), so v0.4.8 can reuse v0.4.6's command for the other kind a device may
  write, `calendar_ics` (`DEVICE_KINDS`, `app/src/lms_link.rs:817`): the same check (`finish_with`, `:858-876`, which
  accepts an empty personal calendar, `:835`) and the same save to the account (`store_source`, `:801-805`).

v0.4.8 is this spec's placement. Quinn is asked about it once, in v0.4.6's §5 Q3; v0.4.4 asks nothing of its own (§8 Q4).

### D5. The "needs sign-in" signal

**D5.1 It is a source issue, through the seam L7 built.** `engine/src/source_issues.rs` keeps one open `heads-up` in `info/`
per key:
- `raise` opens one unless an open item already has the key (`:35-51`);
- `clear` closes every open item with it, and writes nothing if none is open (`:53-59`);
- every write goes through `info::open_info` / `close_info`, journal first (`:7-8`).

The read model already puts such items in its issues panel (`issues_panel.sources`, `engine/src/surface.rs:1795-1810`,
`:1819-1834`) and keeps them out of "good to know" (`:1760-1770`). Two places draw that list, and only two: Settings →
Sources, which shows each item's title and its body's first line (`sources.js:388-397`), and the shell's Status list,
which shows the title alone with the note "Needs you" and turns the Status dot red while any item is open
(`shell.js:123-124`, `:137-140`). No page called Today draws it (§1).

**D5.2 The key: `login:<id>:<device>`.** `PREFIXES` (`source_issues.rs:22`) gains `"login:"`. No existing key starts with
it: nothing outside `docs/` contains `login:`. `<device>` is `journal::device_name()`, the name every journal record
already carries (`engine/src/journal.rs:74-82`, `:288`), and the one the scheduler's device check uses
(`scheduler.rs:568-577`). A row's `id` can never hold a colon (D2), so the device is everything after the second colon,
even when a device name has a colon of its own.

**Why the device is in the key.** Logins are kept per computer (`CRED_PERSIST_LOCAL_MACHINE`, `credentials.rs:35`), but
`info/` syncs (`ids.rs:23-24`). With a key of `login:<id>` alone, take a student with two computers that both run
coursework, where one has a broken login and the other a good one. The broken computer raises the item on each run, and
the good one closes it on each run. The item would flicker, and on the good computer's timeline the breakage would be
invisible half the time, which VISION forbids (`:99-100`). With the device in the key:
- each computer raises and clears only its own item;
- every computer still shows every item;
- a restored second computer that has the block but no saved login raises its own item at its first run ("sign in on
  this computer"), which is exactly right.

**Where this differs from the signed relay spec.** The relay spec (C5 §3-§4, `c5-relay-fetch-design.md:224-337`) has a
login card, a Settings → Logins screen and a pause. This spec differs from it in four ways, and Draft E's re-cut has to
record all four:
1. **The key.** C5 has `login:<source>` (`:321`). This spec keeps that prefix and adds the device, for the reason above.
2. **The kind.** C5 has `kind: notice` (`:321`). This spec uses `heads-up`, because `is_source_issue` accepts only that
   kind (`source_issues.rs:25-27`) and the read model's issues panel is built on it.
3. **The target written.** C5's Settings command "writes the same `knowlu/<profile_id>/<source>` credential the wizard
   writes" (`:328-330`), the derived one. This spec writes the target the vault's config names (D3.2), held to D3.3's
   guard. The two have the same shape. They differ only when the config names another profile's id, as a restored or
   moved vault's does (D11).
4. **Who closes the item.** In C5 the command "closes `login:<source>` on success" (`:330`), and that close is the exit
   from the relay's pause (R-C5-plan-4, `:326-337`). Here only the next coursework run closes it (D3.5). v0.4.4 has no
   pause, so the run still tries the site and closes the item when the new login works. **Under the relay's pause that
   no longer holds:** a paused site is not fetched, so the run never closes its item. So when the relay adds its pause,
   Sign in again must close, or un-pause, this computer's item itself, or the student is stuck in the loop R-C5-plan-4
   forbids. Until then, the run is the one closer.

Two more differences are not left open. C5's zyBooks host is `*.zybooks.com` (`:230`), and the table now uses exactly
that (D1). C5's Settings → Logins builds one row per `PORTAL_SOURCES` entry (`:327-328`); Settings → Sources' rows (D6.2)
are that screen, one per table row with a `login`. §8 Q6.

**D5.3 Who raises and clears it, and when.** Only the `coursework` run, acting as `agent:knowlu.coursework` (`MAP_ACTOR`,
`coursework.rs:1025`), which is the relay spec's `opened_by`. The run's own write context is `agent:coursework`
(`:1885-1889`), and each item is re-actored to `agent:coursework.<created_by>` (`:419-426`). So the raise and the clear
take their own context, with `MAP_ACTOR` and the run's `via` and `run_id`, as the mapping cards already do. Both actors start `agent:`,
so `provenance::is_agent` holds. The run acts per row that has a `reader` and an enabled block.

**How a run's result reaches the decision: one value per row, one function.** The run has two paths. Every signed-in
student is on the account's, `collect_cloud`; a vault that cannot reach its account takes the local one, `collect`. Injected
readers always take the local path (`coursework.rs:1923-1937`), and `collect_cloud` is not exercised by the module's
tests (`:1121-1126`). So a design that only the local path proves would leave the students' path unproven. It is
decided this way:
- **Both paths reduce each row they act on to one `RowOutcome`:** `Read`, `NoLogin`, `Refused`, `Failed` or `NoStore`.
  The value is built at two points: the credential read, and the result of the site's fetch.
- **The credential read.** Today each read turns its error into text at once: `coursework.rs:1081-1086` (the account's
  path), `:718-719` and `:793-794` (the local path). After v0.4.4 the read goes through the credential interface
  (D7), whose errors keep their kind. On the account path the kind becomes the outcome there. On the local path the
  fetcher returns a `SourceError`, so `SourceError` gains two variants that carry the kind out: `NoLogin(text)` for no
  saved login or one that cannot be decoded, and `NoStore(text)` for no credential store on this system. Their text is
  the store's message, exactly as today, and `collect` prints both as today's `"<id>: fetch failed (<text>); nothing
  changed"`, so no warning line changes. `SourceError` is used only in `coursework.rs`, `zybooks.rs` and `vhl.rs`.
- **The fetch.** `Ok` is `Read`; `SourceError::NotLoggedIn` is `Refused`; `SourceError::Failed` is `Failed`.
- **One function decides:** `sites::apply_login_signal`, given the run's outcomes, this computer's name, the write
  context and the dry-run flag, raises and clears by the table below. Both paths hand it their outcomes, and nothing
  else in the run raises or clears a `login:` item.
- **The stores are injectable.** The run takes the credential store as an argument (D7.3), so a test can give the
  account's path a store that answers "not found" and prove that path raises, with no vendor and no network (§4).

| Outcome | What it does |
|---|---|
| `NoLogin`: no saved login at the configured target, or one that cannot be decoded (`CredError::NotFound` or `Blob`) | Raise |
| `Refused`: the site refused the sign-in, or the pages around it were not those of a signed-in student (`SourceError::NotLoggedIn`; the run's lines at `:1092`, `:1099`, `:1727`) | Raise |
| `Read`: the site's fetch worked | Clear |
| `Failed`: a network or server failure, any other credential-store error, or a refused `base_url` (D2.1) | Nothing. A login problem is not proven |
| `NoStore`: no credential store on this system (D7's stub) | Nothing |
| This computer has an open item for a site whose block is gone or disabled, or whose id is no longer in the table | Clear, so a stale item does not outlive its cause |
| `--dry-run`, or the run is gated (`entitle.rs`) | Nothing. The gate returns before the step runs |

**A refused zyBooks sign-in becomes `NotLoggedIn`.** Today `zybooks::signin` answers a reply of `success: false` with
`SourceError::Failed("zybooks signin rejected (bad credentials or SSO-only account)")` (`engine/src/zybooks.rs:661-672`),
and its test pins that class (`:1277-1289`). By the table above, a changed zyBooks password would then do nothing,
which is the failure this decision exists to prevent. So that one branch returns `NotLoggedIn` with the same text.
- **Why it is right, not only convenient.** `SourceError`'s own comment says `NotLoggedIn` means "the credentials or
  session are the problem", and that its "session invalid" line "is the one that tells Quinn a password needs
  re-entering" (`coursework.rs:56-58`, `:64-69`). A refused sign-in is exactly that. The comment's list for `Failed`
  ("a rejected signin", `:70-71`) changes with it.
- **What changes.** The run's line for a refused zyBooks sign-in reads `zybooks: session invalid (zybooks signin
  rejected ...)` instead of `fetch failed (...)`. That is a log line, which no reference and no app code reads (the
  message appears only at `zybooks.rs:670` and in that test). Discovery's error line does not change, because it
  prints the message alone (`coursework.rs:1647`). The test at `:1277-1289` changes its expected class and keeps its
  check that the password never appears.
- **What does not change.** Every other `Failed` in the reader stays `Failed`: a transport error (`:589-598`), a reply
  with no token or no user id (`:673-686`). `zybooks.rs` changes in this one branch and in one attribute (D7.3); its
  other code is untouched (D14).
- **What is not known.** Whether zyBooks answers a wrong password with a `success: false` reply, as the code and its
  test assume, or with an HTTP error status, which `open_json` turns into `Failed` (`:589-598`). §7 item 17 has the
  check, and it is made before T5 starts. Item 18 is the same check for VHL.

**Where the sign-in happens, and where it does not.** The outcome is the device's, on both paths, because the sign-in
happens on the device on both: zyBooks' sign-in, book list and payload fetch (`zybooks.rs:738-746` for the account's
path; `coursework.rs:720-746` for the local one), and VHL's sign-in and dashboard fetch (`vhl.rs:589-618`). What
differs is the parse after the fetch:
- On the local path the parse runs on the device, inside the fetcher, so a page that does not parse as a signed-in
  dashboard (`vhl.rs:153-172`) is `NotLoggedIn` there, and raises.
- On the account's path that parse runs on the server, which reports it as a warning line, `vhl: session invalid
  (...)` (`cloud/supabase/functions/ingest-coursework/handler.ts:172-177`), appended to the run's warnings as text
  (`coursework.rs:988-995`). The device's outcome is `Read`, because the sign-in worked, and the item is cleared.
  That is correct for a *login* signal: the login is not the problem. The page that changed shape is v0.4.5's to show,
  through route health and its one plain line (roadmap 5.3 parts A, C and D, `:940-943`; "nothing parsed" is in part
  G's list, `:961`). The run's step is still WARN, as today.
- The run does not read the server's warning text to decide anything. That would make a server sentence a contract.

The local path is used only by a vault that cannot reach its account (D4.5), so the difference touches a signed-out
vault only.

**D5.4 Words that do not overclaim.** `Refused` covers more than a wrong password. For VHL, on the device, it means any
of these:
- the sign-in form or its token was missing (`vhl.rs:450`, `:494`);
- the page after the sign-in had no schools list, or one that could not be read (`:510`, `:518`). The code's own words
  for the first are "login rejected, or the form/page shape changed" (`:511-512`);
- the page had no open enrollment (`:540`), or had one with no dashboard link (`:552`);
- on the local path only, the dashboard did not parse as a signed-in one (`:153-172`; D5.3).

For zyBooks it is a refused sign-in (`zybooks.rs:668-672`, after D5.3's change; its own words are "bad credentials or
SSO-only account"), or a book list or book payload that reports `success: false` (`require_success`, `:408-427`, called
at `:697` and `:729`). So the item never says the password is wrong.

The meaning, for `console-ui` and Quinn to word:
- **Title**, which names the site and the computer: "<name> needs you to sign in again on <device>".
- **Body, first line:** Knowlu could not sign in to <name>. Either the saved login has changed, the account signs in
  only through your school, the site has changed its sign-in page, or you have no class there right now. Settings →
  Sources has Sign in again.
- For a missing login, the first line is: no <name> login is saved on this computer.

**Why the title names the computer.** Settings → Sources shows the title and the body's first line (`sources.js:389`).
The shell's Status list shows the title alone, with the note "Needs you" (`shell.js:124`). Items sync (D5.2), so a
student with two computers can have two open items for one site. Without the computer in the title, the Status list
would show two identical rows, and neither would say which computer needs the student.

**Another computer's item turns this computer's Status dot red.** The dot is red while any source item is open
(`shell.js:137-140`). I keep that: the student owns both computers, and VISION asks that failures be visible
(`VISION.md:183`). The title says which computer it is, and Settings offers nothing on this computer for it (D6.2). The
cost is a red dot whose fix is on another computer. Changing that would need the page to know this computer's name and
to read keys, which D5.5 avoids. §8 Q8.

The item never carries the site's own error text. That stays in the run's log line, which never syncs.

**D5.5 The read model and the three references.** The read model's shape does not change. `SourceIssueRow` already carries
the `close_key` (`surface.rs:1795-1802`), and the panel's `sources` list is left out when empty (`:1806`). None of the three
reference vaults holds a `login:` item, so `surface-today-{s1,s1-migrated,full}.json` stay byte-identical, and
`engine/tests/surface_oracle.rs:38-40` passes unchanged. Settings does not parse keys: the Sources command (D6.1) says per
row whether this computer's item is open and which other computers have one.

**D5.6 Known limits.**
- Until the relay, a site that keeps refusing still gets a sign-in attempt on every run. The relay adds the pause.
- A computer that is renamed leaves its old item open. The student can close it, since `close_info` is a console command
  (`app/src/commands.rs:408-414`).
- With "This computer only", nothing syncs, so each computer sees only its own items.
- **A Mac may have no name.** `device_name()` reads `KNOWLU_DEVICE`, `COMPUTERNAME`, then `HOSTNAME`, and otherwise
  answers `unknown` (`journal.rs:74-83`). On a Mac, `COMPUTERNAME` does not exist, and `HOSTNAME` is usually a shell
  variable that an app opened from the Finder does not inherit (`unverified`). Two Macs would then share the key
  `login:<id>:unknown`. No Mac build ships before v0.4.23, which must give a Mac a real name first (§7 item 15).

### D6. Settings → Sources and the class page's Sources row (F-18)

**D6.1 One read command for both pages.** The console command `sources_status()` (`app/src/sources.rs`, console list) calls
one read-only engine function, `sites::status(vault, device)`. It returns one entry per table row:
- `id`, `name` and `logo`;
- whether this vault's config has the row's block, and whether `enabled` is true. The engine's own truthiness test decides
  that (`coursework.rs:1078`, `:1718`);
- whether a login is saved at the configured target (the interface's `exists`, D7). The secret is never read;
- whether this computer's `login:` item is open, and the names of other computers with an open one;
- the classes the row maps to: the `course` values under its `mapping_field`.

The engine computes all of this; `commands.rs` computes nothing (CLAUDE.md). It is not added to the read model, so the
three references cannot move (D5.5).

**The last read time is v0.4.3's, not this command's.** v0.4.3's note (F-17, its D4) adds a pure
`runs::source_reads(vault)` behind a read-only console command `source_reads`. For zyBooks and VHL it reads the newest
`coursework` run whose step for that site counts (`docs/specs/2026-12-01-v043-shown-design.md:123-164`, the rule and the
command at `:149-154`, worktree `v043-note`, draft r2, after its review r1). The step's name is the row's `id` (D1.1), so
Settings joins the two answers by `id`, and `sites::status` does not compute a time again. If v0.4.3's re-review changes
this, the plan reads it again.

**D6.2 Settings → Sources** (`carried/sources.js`). It gains one row per table row, after the Blackboard, Google and
School email rows.

**Each table row replaces v0.4.3's plain row with the same id.** v0.4.3's T13 adds a plain row for zyBooks and for VHL
when the site is `enabled`: a name and a read time, with no control (`2026-12-01-v043-shown-design.md`, D4, "Where it
shows", worktree `v043-note`, r2). Those are the sites `zybooks` and `vhl`, the ids of the table's two rows (D1.1). T9a
draws the table's row in their place and stops drawing them, so a site never has two rows, and the read time moves onto
the table's row. v0.4.3's plain rows for the calendar feeds and the LMS feed are not table rows, and stay as v0.4.3
leaves them.

A table row shows one of these states:
- **Connected and working:** shows the last read time from `source_reads`, when it has one. Its action is Sign in again.
- **Needs sign-in on this computer:** shows Sign in again as the row's one red action. The red is for an action only
  (the design-system rulings).
- **Needs sign-in on another computer:** says so, with that computer's name, and offers nothing. Signing in here cannot
  fix that computer.
- **Not added:** shows Add.
- **Turned off in the settings file:** says so, and offers nothing. Only a hand-edit turns a site off, so Settings does
  not offer to undo one.

The existing `set-src-issues` list keeps showing every source issue as it does today.

**D6.3 The class page's Sources row** (`app/static/js/pages/class.js`). Today the page has a head, Due, Grade, which
points to `#settings/sources` (`class.js:75-79`), and Meets. It has no Sources row. The new row lists the table rows whose
mappings name this class's slug, each with its state from D6.1, and links to Settings → Sources. It is hidden when no row
maps to the class.

The school's calendar feed, Blackboard grades and mail are not table rows in v0.4.4. They join the row as their waves
fill their rows (5.3 B, `:941`). A second hand-made list of sources for this one page would break constraint 9.

### D7. Credentials behind one interface (M-05, the interface half)

**Today there is no interface, only `cfg`.**
- The engine reads through `engine/src/wincred.rs`, which is Windows-only as a whole file (`engine/src/lib.rs:156-157`;
  `wincred.rs:43`).
- The app writes, checks and deletes through `app/src/credentials.rs`, also Windows-only as a whole file (`:7`;
  `app/src/lib.rs:6`).
- The app also reads with the engine's reader directly, at `account.rs:128-132` and `onboarding.rs:1031`.
- Each engine caller carries its own off-Windows stub (`coursework.rs:810-832`, `:1183-1196`, `:1678-1689`;
  `engine/src/cloudmodel.rs:138-160`).
- Even `target_for` (`credentials.rs:17`), which is only string formatting, is Windows-only. So the scaffold
  (`scaffold.rs:562`, `:596`, `:683`) cannot compile off Windows.

**Decided.**
1. **One trait in the engine, in a new file `engine/src/credstore.rs`:** read, write, exists and delete, by target. Plus one
   function that returns this system's store. On Windows the store is today's code:
   - `wincred::read_credential` for read;
   - the bodies of `credentials::write`, `exists` and `delete` for the other three, moved into the engine's Windows half.

   The engine and the app then share one implementation per system, and v0.4.23 adds the Keychain in one place.
2. **`app/src/credentials.rs` becomes a thin front over the trait.** It keeps the same four public names and signatures,
   so most callers do not change. Its Windows code moves into the engine's Windows half, so the module, and
   `target_for` with it, stops being Windows-only.
3. **The engine's callers move to the trait** (`coursework.rs:718`, `:793`, `:1081`, `:1640`, `:1659`; `cloudmodel.rs:140`),
   and their own off-Windows stubs go. Off Windows, the store's answer is the stub's.
   - **The store is an argument.** The coursework run, its two paths, discovery and the session read take the store
     they use as an argument. Production passes this system's store; a test passes a fake. That is how D5.3's test
     reaches the account's path with no real Credential Manager and no network. The plan picks the shape that touches
     the fewest existing test calls of `collect` (`coursework.rs:3164`, `:3187`, `:3207`, `:3235`, `:3265`), for
     example a sibling function that `collect` wraps.
   - **One attribute in `zybooks.rs`.** With its stub gone, `collect_cloud` compiles on every system, and it calls
     `zybooks::fetch_payloads`, which is `#[cfg(windows)]` today (`zybooks.rs:737-738`). Its body calls only
     functions with no such gate (`signin`, `fetch_zybook_codes`, `fetch_assignments`; `:661`, `:690`, `:716`), so
     the attribute goes. Nothing else in the reader changes for this.
4. **The stub off Windows.**
   - `read`, `write` and `delete` fail with the text the existing stubs already use: "credential store unavailable on this
     platform" (`coursework.rs:817-819`, `:829-831`, `:1194`, `:1687`; `cloudmodel.rs:159`).
   - The failure is its own kind, not `NotFound`, so D5 can tell "no store here" from "no login saved" and never raises
     on it.
   - `exists` answers false.
   - Nothing panics.

   **What a run says off Windows, today and after.**
   - Today a coursework run off Windows never reaches the account's path. `cloudmodel::resolve` needs the session from
     the store (`cloudmodel.rs:164-167`), and the stub refuses (`:157-160`). So the run takes the local path, whose stubs
     give one line per enabled site: `"<id>: fetch failed (credential store unavailable on this platform); nothing
     changed"` (`coursework.rs:817-819`, `:829-831`, through `collect`, `:1731-1733`). After v0.4.4 the line is the same,
     from the trait's stub.
   - The account path's own stub, one line `"coursework: credential store unavailable on this platform"` (`:1183-1196`),
     cannot be reached today, and it goes.
   - Discovery's stub answers `"errors": ["credential store unavailable on this platform"]` whatever it is asked
     (`:1678-1689`). After v0.4.4, discovery runs its one loop on every system, so off Windows each site that has a target
     reports `"<id>: credential store unavailable on this platform"`, the same shape a Windows failure has (`:1647`,
     `:1669`). This is the one off-Windows wording change. No test pins the old wording (`credential store unavailable`
     appears at the five sites above and in no test), and no Mac build ships before v0.4.23.

   The stub is not new behaviour. It is today's off-Windows answer, given from one place instead of five. It also has to
   ship with the trait. Without it, the engine stops compiling off Windows, and v0.4.3's engine job on macOS (`:1055`)
   goes red.
5. **Kept exactly.**
   - Every target string. Targets keep their shape (5.10, `:1269`).
   - The Windows `Display` text of every error, for example "no credential '<target>' in Credential Manager (error <code>)",
     which `wincred.rs`'s own tests pin.
   - The redacting `Secret`.
   - Strict blob decoding, and the UTF-16 byte count (`credentials.rs:21-24`).
   - Delete of a missing item is an error (`credentials.rs:58-59`).
   - `CRED_PERSIST_LOCAL_MACHINE`.
   - The 1,280-character session cap (`account.rs:109-121`), which stays where it is.

   The error type is `contract-engineer`'s choice: a new variant on `CredError` or a wrapper. The one condition is that no
   Windows message changes.
6. **The Keychain question is not answered here.** On a Mac, the app writes an item and a separate binary, the engine,
   reads it. Whether that works without a prompt depends on the signing identity. Only a signed build can answer it: the
   spike's Keychain half (`:1058`), and the inventory's M-05 note. The trait does not assume an answer. If the engine
   cannot read the Keychain directly, v0.4.23 changes how the engine is handed a login, behind this same trait.

**Who.** `wincred.rs` and `credentials.rs` are on the contract list, and `credstore.rs` is credential code. So
`contract-engineer` (Opus 5.5, xhigh) writes all three, and `contract-reviewer` (Opus 5.5, xhigh) reviews the diff.
**Recommend** that Quinn add `engine/src/credstore.rs` to the contract list with the test in D2 (§8 Q1).

### D8. The Windows-only calls gated, and app data with a Mac branch (M-06, M-07)

**D8.1 One function decides the app-data base, in the engine.** Today three places read `LOCALAPPDATA` themselves:
- `engine/src/entitle.rs:139-142` (the gate);
- `app/src/state.rs:287-295` (`app_data_root`);
- `app/src/main.rs:124` (the flat-layout fold).

`app/src/commands.rs:702-706` only names the variable in an error message: it calls `state::app_data_root()`, so it is
not a fourth reader. Its message is reworded so it does not name `LOCALAPPDATA` (T10b).

The new function is `entitle::app_data_base()`, beside `app_data_root_in` (`entitle.rs:67`):
- **Windows:** `%LOCALAPPDATA%`, non-empty, as today;
- **macOS:** `$HOME/Library/Application Support`;
- **any other system:** none.

All three places call it. Its pure core takes the system and an environment lookup as arguments, so both branches are
tested on any machine. Both binaries already add `knowlu` to the base (`entitle.rs:67`; `state.rs:278-281`).

So **the Mac's app-data folder is `~/Library/Application Support/knowlu/`.** Draft A's S7 leaves the name to this spec
(Draft A `:44`). Lowercase `knowlu` keeps one rule on both systems, in both binaries. Draft A's S9 puts CLAUDE.md's line
for it at v0.4.23, in Quinn's words (Draft A `:46`).

**D8.2 This closes the gate's hole off Windows.** `entitle::gate` returns "run" when `LOCALAPPDATA` is unset
(`entitle.rs:136-142`), on purpose, for an engine run outside a user session. On a Mac that variable never exists. So
without this seam, every gated command (`coursework`, `ingest`, `grades`, `judge`, `sync`) would run on a Mac with no
entitlement check at all. After it, the Mac reads its cache under the Mac folder, and the refusal is the same named line.
"No base at all" still means run, as the comment rules.

`entitle.rs` is on the contract list, so this is `contract-engineer`'s change. Its test is beside the spawned-binary test
(`engine/tests/entitlement_gate.rs:313-347`), which today points the child at a temporary `LOCALAPPDATA` (`:331`). It
gains the same test with `HOME` on macOS, so the macOS job proves the gate refuses there too.

**Until this lands, the macOS job proves less than it seems.** The spawned test sets `LOCALAPPDATA` on the child
itself (`:331`), and `gate` reads that variable on any system (`entitle.rs:139-141`). So the test passes on v0.4.3's
macOS job today, while a real Mac, where nothing sets the variable, is never gated. After D8.2 the macOS branch reads
`HOME` and ignores `LOCALAPPDATA`. So the existing test is kept for Windows only, and the macOS twin sets `HOME` and
writes its cache under `<HOME>/Library/Application Support/knowlu/`. Each one is gated by `cfg`, so the Windows test
is exactly as strong as today.

**D8.3 The calls that do not compile off Windows, gated.** The `windows` crate is a Windows-only dependency
(`app/Cargo.toml:86-99`). So the macOS job's first build finds every ungated use. The ones known now:

| Call | Where | Off Windows |
|---|---|---|
| Opening a URL (`ShellExecuteW`, then `rundll32.exe`) | `app/src/account.rs:646-669` | `open <url>` (D11) |
| The OS build for an issue report (`RtlGetVersion`) | `app/src/report.rs:181-192` | The system's name only. v0.4.23 decides what a Mac report says |

**The calls that compile but do Windows things,** which are gated so a Mac does nothing wrong:

| Call | Where | Off Windows |
|---|---|---|
| Opening the vault folder (`explorer.exe`) | `app/src/tray.rs:125` | `open <folder>` |
| Ending a step's process tree (`taskkill /T`) | `app/src/scheduler.rs:597-611` (gated at `:598`) | Already gated. The plain kill after it runs. A process-group kill is v0.4.23's |
| The fatal-error dialog; waiting for a process to end | `app/src/main.rs:10-21`; `app/src/profiles.rs:272` | Already gated. Left as is |

The webview calls the portable rule names (`data_directory`, `additional_browser_args`, `with_webview`; `mail.rs:558`,
`:572`; `grades.rs:584`, `:628`; `lms_link.rs:181`) are not moved in v0.4.4. The rule is about new windows (`:1075-1077`),
and the spike's webview half decides what each one becomes (`:1057`).

**D8.4 What still does not work on a Mac after v0.4.4.** Setup refuses without `USERPROFILE` (`onboarding.rs:243`, `:549`).
The Mac vault folder is Draft A's S2 (`~/Knowlu/`), and the vault root and backups are v0.4.23's. No Mac build is offered
before then (Draft A §5). So v0.4.4 makes the app compile and its tests pass on a Mac. It does not make it run end to end.

### D9. The engine found by its own file name (M-20); a new vault's config names no store (M-21)

**D9.1 M-20.** The engine's file name is built as `knowlu-engine` plus the system's executable suffix
(`std::env::consts::EXE_SUFFIX`, which is `.exe` on Windows and empty on a Mac). That is used:
- in `scheduler::engine_exe` and in its error message (`app/src/scheduler.rs:209`, `:213`);
- in the build script's placeholder (`app/build.rs:74`). The build script must take the suffix from the *target*
  (`CARGO_CFG_TARGET_OS`), not from the machine running the build. Today it always writes
  `binaries/knowlu-engine-<triple>.exe`, so on a Mac `tauri-build` looks for a file without `.exe`, finds nothing, and
  fails before a single test compiles (`build.rs:15-21`: "a missing file is a hard error"). The inventory's M-20 row does
  not list this one. `app/tests/bundle_config.rs`'s pins of the build script do not change. They pin only the stem
  `binaries/knowlu-engine-`, the use of `TARGET` and the `rerun-if-changed` line (`:119-138`), never the `.exe`. One
  other test in that file runs `powershell.exe` to parse the release scripts (`:91-110`); it is Windows-only by nature
  and gets `#[cfg(windows)]` in T10c (D10);
- in the app tests that run the built engine by path: `app/tests/onboarding.rs:1386`, `app/tests/registrar.rs:40`,
  `app/tests/scheduler.rs:352-353` and `app/tests/week.rs:117`, `:136`, `:169`. The tests that only build an argv from a
  made-up path such as `C:\bin\knowlu-engine.exe` (`scheduler.rs:100`, `:152`, `:752`) run no file, and are left alone
  unless the first macOS run says otherwise.

On Windows every name is the same as today. The release scripts are not touched: they build Windows only until v0.4.23.

**D9.2 M-21.** The two comment lines `scaffold.rs:559-560` write into a new vault's `config/ingest.yaml` become:

```
# Passwords are NOT here. They live in your operating system's credential store under
# the credential_target names below.
```

These are B2's words for the same thing ("your operating system's credential store", B2 D5), so the vault and the privacy
page say it the same way. Quinn ruled that storage is described without naming Windows: ledger row 08:48, round 5 (2),
"storage without naming Windows". The `sites` module holds the two lines once. Setup and Add a source (D4.2) both write
them from there.

**The wizard's own line still names Windows, and stays.** Its login panel says "Stored in Windows Credential Manager on
this machine" (`wizard.js:80`). It is left as it is in v0.4.4: setup is not rebuilt (D1.5), the wizard runs only on
Windows until a Mac build ships (not before v0.4.23, Draft A §5), and on Windows the line is true. v0.4.23's Mac work rewords it, or v0.5.0's
new setup replaces it, whichever comes first. Settings' new panel does not name Windows (D3.6).

**The pin.** Today nothing pins these bytes. `app/tests/scaffold.rs:779-803` checks pieces of `ingest_yaml` with
`contains`, and does not check the comment. T1 adds a whole-bytes pin with today's text first. The commit that changes the
wording changes the pin too, and its message says why, the way the read-model references are handled. The test input at
`coursework.rs:4530` keeps the old text on purpose: it is an existing vault's file, and existing vaults keep their
comment forever (5.10, `:1270`).

### D10. The macOS job compiles the app and becomes required (M-04, second step)

v0.4.3's plan adds the job `test-macos`: `runs-on: macos-latest`, `needs: changes`, `if: ${{ !cancelled() }}`, every step
keyed on `needs.changes.outputs.code != 'false'`, and `cargo test -p knowlu-engine`. It never reads `CI_SELF_HOSTED` and
is not required (`docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md`, "The exact change", item 3, worktree
`v043-note`, draft r2). v0.4.4 changes that same job:
- its test step becomes `cargo build --workspace` and `cargo test --workspace --no-fail-fast`, so the app builds and its
  tests run;
- the tests that touch the real Credential Manager stay Windows-only. The whole of `app/tests/credentials.rs` already is
  (`:1`). In `app/tests/account.rs`, `onboarding.rs` and `scheduler.rs`, each test that takes the file's `CREDMAN_LOCK`
  (`account.rs:204`, `onboarding.rs:250`, `scheduler.rs:84`) gets `#[cfg(windows)]`, and so does every helper left unused
  off Windows. It is `cfg`, never `#[ignore]`, so the three tests ignored by design stay three. Their Keychain twins are
  M-22, at v0.4.23;
- **the shared lock itself is Windows code.** `app/tests/support/credman_lock.rs` uses the `windows` crate with no gate
  (`:18-22`, `:43-58`), and the app's `windows` dependency exists only on Windows (`app/Cargo.toml:86-93`). Each file
  includes it with `#[path = "support/credman_lock.rs"] mod credman_lock;` and declares its `CREDMAN_LOCK` static
  beside it (`account.rs:201-204`, `onboarding.rs:247-250`, `scheduler.rs:81-84`; `onboarding.rs` also has a struct
  holding the guard, `:254`). Gating only the tests would still leave three test binaries that do not compile on a
  Mac. So the include line, the static and anything that names the lock's types get `#[cfg(windows)]` in each file.
  The support file is not edited;
- `bundle_config.rs`'s PowerShell parse test (`:91-110`) gets `#[cfg(windows)]` (D9.1);
- T7's new `app/tests/sources.rs` (D3) is written with these gates from the start (§4), so T10c only checks it;
- zero warnings holds there as on Windows, because the workflow-wide `RUSTFLAGS: "-D warnings"` (`ci.yml:13`) applies to
  every job.

`engine/tests/workflows.rs` pins the job:
- v0.4.3's pin of `test-macos` is widened to the workspace commands;
- **its runner stays `macos-latest` when the job becomes required; it is not pinned to a named image.** The M-03 plan
  leaves this to v0.4.4 (its change 3, r2). Why:
  - it is the image Draft A names (Draft A `:156`);
  - the Windows `test` job, which is required today and which this job shadows, floats on `windows-latest`
    (`ci.yml:75`; required at `workflows.rs:280`);
  - v0.4.3's pin already asserts the literal `macos-latest`, so a change of image is a deliberate edit to `workflows.rs`.

  `cloud-rls` pins `ubuntu-24.04` and its test forbids `ubuntu-latest` (`ci.yml:297`; `workflows.rs:474-475`). The macOS
  job shares only its form: one plain value, never the self-hosted switch. The cost is that a new macOS image can turn a
  required check red with no change of ours, as a new Windows image can today. The fix is then one commit that pins the
  last good image in `ci.yml` and in `workflows.rs`'s pin together. The job is never added to the self-hosted switch test
  (`:207-218`), whose three jobs fall back to hosted images while the switch's runner is a Windows machine;
- the docs-only test (`docs_only_changes_still_report_the_three_required_checks`, `:279-318`) adds `test-macos` to its
  list of jobs (`:302`) and is renamed for four. So a docs-only PR still reports the job, which a required check needs.

**The first run is a count, and it can stop the task.** T10c follows v0.4.3's stop rules ("Stop conditions"):
- a test this spec does not name fails on the first macOS run: stop and list it, and do not gate or loosen it without a
  new plan;
- the app does not compile on macOS without a source change outside T10b's files: stop, and the plan is redone with what
  the build found (§7 item 4);
- a Windows test would get weaker: stop.

"Required" is a branch-protection setting on GitHub, not a file. The main session turns it on once the job has passed on
`main`, with Quinn's go. From then on, every PR is compiled on a Mac (`:1056`).

### D11. `account.rs`: one turn, and what it holds

**Its place in the queue.** Constraint 4 (`:510-576`) allows one change at a time to `app/src/account.rs`, in this order:
1. v0.4.1's T4a and T5;
2. v0.4.2's two changes: B2's T4 (`account.rs:24-25`, the two version constants) and C1's terms re-acceptance (C1's draft
   edits `privacy_gate`, `privacy_status`, `record_consent_at` and `PrivacyCache`);
3. v0.4.4;
4. v0.4.10 and later.

v0.4.4's change is cut from a `main` that already holds both of v0.4.2's, and it is one PR. Line numbers will have
moved by then, so the plan finds each edit by function name. The other v0.4.2 drafts add no `account.rs` change: the
rejoin note says "Nothing changes in … `app/src/account.rs`"
(`docs/specs/2026-12-01-rejoin-after-membership-ends-design.md:49`, worktree `v042-rejoin-note`), and the
second-subscription guard says "No app change" (`2026-12-01-second-subscription-guard-design.md:590`, worktree
`v042-guard-note`).

**What the turn holds.**
1. **Always: Delete my data deletes every saved homework-site login this vault uses.** Today it deletes only the derived
   target `knowlu/<profile_id>/<id>` for two names (`delete_local_data`, `account.rs:1760-1765`), after the vault is gone
   (`:1738`). That misses a real case, not only a hand-edit:
   - *Restore from a backup* copies the backup's whole vault, `config/` included, to a new folder. A backup copies the
     whole working tree (`app/src/commands.rs:442-443`), and the restore copies that mirror whole with `copy_tree`
     (`onboarding.rs:840-848`, the copy at `:845`). A new folder is a new profile id (`engine/src/entitle.rs:86-92`). So
     the restored vault's config names the old profile's targets, while Delete my data derives the new one.
   - An adopted vault that was moved is the same (`onboarding.rs:340-358` registers the folder and leaves its config as
     it is).
   - Today the gap is small: setup is the only writer, and it wrote the old targets on the computer the backup came from.
     After v0.4.4, Sign in again writes to the config-named target on *this* computer (D3.2). So a student who restores,
     signs in again and then deletes their data would keep that login, which breaks the privacy page's promise that
     Delete my data removes "your coursework logins in Credential Manager" (`site/privacy.html:217`).

   **Decided.**
   - **Read before removing.** `DeleteSteps::delete_local_data` (`account.rs:1963-1968`) reads the config's
     `coursework.<id>.credential_target` for every table row with a `login`, before `delete_local_data` removes the
     vault. It reads through the engine's loader, as D3.2 does. The session target already comes from the config
     (`self.cfg.session_credential_target`, `:1967`), so this follows a pattern the file already has.
   - **Delete both kinds.** `delete_local_data` deletes each derived target, as today, looping over the table's rows
     with a `login` instead of two names. It then deletes each config-named target that passes the guard.
   - **The guard is D3.3's,** `credentials::is_own_login_target`, the same function Sign in again and Add use. A
     hand-edited config can name any entry in Credential Manager, and Delete my data must never delete something
     Knowlu did not write, just as Sign in again must never overwrite one.
   - **Unchanged.** It is still best effort. A config that cannot be read means only the derived targets go, as today.
     The function's other steps and their order are unchanged. Its tests (`app/tests/account.rs:934`, `:1079`, `:2794`)
     call it directly, so the plan picks the signature change with the fewest of them touched.

   **The trade-off.** On one computer, a restored vault and the profile it came from can share a login. Deleting it
   removes the other profile's login too, and that profile's next run raises its own "sign in again" item, so the change
   is visible, never silent. Delete my data also deletes the account (`delete_account`, `account.rs:1948-1951`), so a
   second profile signed in to the same account has already lost its account. I do not check other profiles' configs:
   that would make a deletion path in a contract file read every vault on the machine, to protect a case that is already
   broken. §8 Q7.
2. **Always: the session reads go through the interface** (`load_session`, `account.rs:128-132`; `move_session`,
   `:143-157`). They call the engine's Windows reader directly today. That is D7's work, done in this file's one turn.
3. **Only if Draft A is signed:** opening a URL is gated (D8.3, `account.rs:646-669`). If the signature comes after this
   turn, item 3 becomes its own one-line turn in the queue, after this one and before v0.4.10's.

All three items are `contract-engineer`'s, reviewed by `contract-reviewer`.

### D12. What waits for Draft A, and what rests on Draft C

**Changed 2026-12-02:** nothing in this section waits for a signature any more. Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." The text below is kept as written; read "waits" as "is built and merged on Quinn's rulings, and the draft is signed in the pre-pilot pass".

**Draft A (the Mac).**
- Quinn's answer on the Mac's amendment was "Sign as drafted (Recommended)" (ledger row 08:44, round 4 (4)). The draft
  itself is still unsigned (Draft A §1, r2).
- Constraint 10 says the Mac needs its signed amendment before its first line of work (`:510-576`).
- Draft A's §5 lists, as what its signature unlocks, exactly v0.4.4's six seams (Draft A `:161-167`).
- v0.4.4's macOS job also builds on v0.4.3's job, which itself needs Draft A (`:608`).

**Recommend that the Mac seams wait for the signature.** If Draft A is signed before v0.4.4's work starts (7.4 asks for
it before v0.4.3, `:2265-2278`), v0.4.4 is everything in this spec. If it is not:

| Ships in v0.4.4 either way | Waits for Draft A's signature |
|---|---|
| The site table and its test (D1, D2) | The app-data seam, the gate's Mac branch, and the gated calls (D8) |
| Sign in again, Add a source, the signal (D3-D5) | M-20 and M-21 (D9) |
| Settings' rows and the class page's row (D6) | The macOS job's second step (D10) |
| The credential interface, its stub included (D7), once Q2 is answered yes | `account.rs`'s gated URL opener (D11 item 3) |
| `account.rs`'s Delete my data logins and session reads (D11 items 1 and 2) | |

What waits becomes one Contract release once the signature lands. v0.4.4 is not held for it: the left column is what
students see, and none of it needs a Mac.

The interface is in the left column because it is not Mac work. On Windows it is the one place Sign in again and Add a
source save a login, and the portable rule asks for it from v0.4.4 on (`:1076`). Off Windows, its stub gives today's
answer from one place instead of five (D7.4). It changes nothing a Mac does. This differs from Draft A's §5, which lists
"credentials behind one interface, with a stub off Windows" among the things its signature unlocks. §8 Q2.

**Draft C (the onboarding and the school sign-in).** The roadmap wants it signed before v0.4.4 ships (`:1136`; the order
is 7.4's, `:2265-2278`), so that v0.4.13's spec and the onboarding branch can start.
- **What rests on it.** One thing: widening the password-field guard (D3.6). Draft C names both guard tests as signed
  text it changes (`:1136`), and it changes them for the school password, which v0.4.4 never asks for. Both texts edit the
  same rule. So Draft C's wording has to allow Settings' one homework-site field, or v0.4.4's widening contradicts a
  signed text the day it is signed.
- **Nothing else rests on it.** No school sign-in, no wizard change, no new password kind.
- **If v0.4.4 is ready first,** the whole release waits rather than ship without Settings' login panel, because without
  that panel there is no Sign in again (D3) and no Add (D4). §8 Q3. *(Changed 2026-12-02: it does not wait for Draft C's signature; see the paragraph at the top of this section.)*

The roadmap cites the wizard's guard as `ui_wizard.rs:478-492` (`:1136`). At `d550ea45` it is `:500-516`; the plan
cites it by name.

### D13. Privacy: nothing beyond B2

- **A login is saved in a second place.** Settings saves the same coursework login as setup, under the same target shape.
  The page already describes that store (`site/privacy.html:65`). B2's D5 rewords it to "your operating system's
  credential store", which still fits.
- **A synced note names a site and a computer.** The `login:` heads-up is a vault note, so it is in the account's copy,
  which the page already says the vault has (`:60`). The computer's name is already in every synced journal record
  (`journal.rs:288`). It carries no password, no username, and none of the site's own text (D5.4).
- **The sites are named by kind.** B2's D3 names homework sites by kind. B2's D17 says "adding a homework site needs no
  new policy". Quinn ruled the same: ledger row 08:48, round 5 (2), "sites described by kind, storage without naming
  Windows; sites still named on the website's own list".
- **Where a password goes.** B2's D5 rewrites the page's `:84` into six sentences. Sentence c says a password is "sent
  only to that site's own sign-in". Two things keep that true from v0.4.4, and the table alone would not:
  - zyBooks' sign-in host is a constant in code (`zybooks.rs:34`), and the table test holds it to the row (D2);
  - VHL's is not. It comes from the vault's `base_url` (`coursework.rs:795`, `:1096`, `:1664`; `vhl.rs:615`), so the
    run-time check of D2.1 is what keeps sentence c true for VHL. Without it a config line could send the password
    anywhere, and the page would promise what the code does not do.

  B2 lists one open check on that sentence: whether every host `vhl.rs` posts to belongs to VHL. D2.1 answers it in
  full: the only post that carries the password goes to `{base}/user_session`, `base` must match the row's hosts,
  which are VHL's own, and no redirect can carry the password further, because `ureq` never re-sends a POST body on a
  redirect (D2.1, tested in §4).

- **Delete my data keeps its promise in one more case.** The page says it removes "your coursework logins in Credential
  Manager" (`:217`). D11 makes that true for a restored or moved vault too, which v0.4.4's Sign in again would otherwise
  break. That is a code change, not a word change.

**So v0.4.4 needs no privacy words, as long as B2 ships as drafted.** If B2 changes before it ships, this section is read
again against the signed page. Today's page names zyBooks and VHL (`:61`), and v0.4.4 adds no site, so even today's page
stays true.

### D14. What v0.4.4 leaves alone

The cloud parser (`handler.ts`). The setup wizard (D1.5). The readers' code (`zybooks.rs`, `vhl.rs`), except two small
changes in `zybooks.rs`: a refused sign-in becomes `NotLoggedIn` (D5.3), and `fetch_payloads` loses its Windows-only
attribute (D7.3). `vhl.rs` is untouched; its `base_url` check lives in `coursework.rs` (D2.1). The relay (v0.4.10).
The school's calendar feed after setup (D4.6, v0.4.6) and a personal calendar link after setup (D4.6, v0.4.8). The Mac vault root, backups, the Keychain and the
webview stores (v0.4.23). `release.yml` and `release.ps1`. The three read-model references and the eight frozen
references (CLAUDE.md).

## 3. What must not break

1. **Credential targets keep their shape.**
   - Every target is `knowlu/<profile_id>/<source>`, and the session's is `knowlu/<profile_id>/session` (5.10, `:1269`).
   - The engine reads whatever target the vault names, and Sign in again writes exactly there (D3.2), but only when it
     is a Knowlu login target (D3.3's guard). No write or delete ever touches an entry Knowlu did not write.
   - No new target shape exists anywhere.
2. **Existing vaults' config is never rewritten** (`:1270`). Only Add a source writes it, only when the student presses
   Add, and only the inserted lines. In a config the app made, every other byte stays as it was, line endings included.
   A hand-saved file in the other line ending comes back in the system's ending, as `write_mapping` already does to it
   (D4.2).
3. **Every existing vault's run records look as they do today**, with the same steps (`zybooks`, `vhl`, `sync`), the same
   names and the same count keys (D1.2). The run-records reference is not touched (`engine/src/runs.rs:916-986`).
4. **Names stay byte-identical** (D1.1):
   - the names on the wire to `ingest-coursework`;
   - the actors `agent:coursework.<id>` and `agent:knowlu.coursework`;
   - the uid prefixes, the warning prefixes and the config keys.
5. **`coursework-discover` stays the same.** Its command line and, on Windows, its output bytes do not change for any
   config the app writes. It never writes, and it always exits 0 (`engine-commands.md:81-84`). `coursework` always exits
   0. Off Windows its one error line changes shape (D7.4). A hand-set `base_url` outside VHL's hosts is now refused
   with a named line (D2.1).
6. **No secret appears anywhere.** None in a reply to the page, a log line, a run record, an error message, a heads-up or
   a test name (`credentials.rs:4-6`).
7. **The references do not move.**
   - The three read-model references stay byte-identical, and `surface` never writes (D5.5).
   - The eight Python-written references are untouched.
8. **Windows behaves as it does today in every seam** (D7, D8, D9):
   - the same app-data folder;
   - the same gate;
   - the same engine file name;
   - the same error text from the credential store.
9. **Setup is unchanged.**
   - The wizard's two login panels and the check that counts them stay as they are (D1.5, D3.6).
   - A new vault's config is byte-identical to today's except for D9.2's two comment lines, and only once Draft A is
     signed.
10. **No school password field.** The only password fields are the homework-site logins (D3.6).
11. **Delete my data deletes every homework-site login the vault uses** (D11). That means the derived targets, as
    today, and the targets the config names, which pass D3.3's guard. It never deletes an entry Knowlu did not write, and
    never the session target through this path.
12. **The engine's boundaries hold.** `tauri` never enters the engine. `rank` never calls a model. TLS is `rustls`.
    Every new engine file follows the existing rules (`engine/tests/dependency_boundary.rs`;
    `engine/tests/no_local_runtime.rs`).
13. **Zero warnings on both systems.** That is the only `.rsrc` line on Windows, and none on macOS.
14. **The run's lines stay what they are,** except one: a refused zyBooks sign-in reads "session invalid" instead of
    "fetch failed" (D5.3). No other warning line changes on Windows.
15. **Nothing new starts while the privacy update is owed.** The new Sign in again, Add and Save controls carry the owed
    lock, as every start control does (D3.6).

## 4. Tests

Every behaviour gets its failing test first. The plan places each test in its task.

**Windows-only from the start.** v0.4.3's macOS engine job (its T16) is on `main` before any of this merges if Draft A
is signed in time for v0.4.3. If it is signed late, T16 lands in a later release (§6, "If v0.4.3's T15 or T16 slips").
Either way, every test that touches the real Credential Manager is `#[cfg(windows)]` in the task that writes it, with
its `credman_lock` include and `CREDMAN_LOCK` static gated the same way (D10), so the job finds nothing to gate whenever
it lands. That covers T4a's round trip, T7's `app/tests/sources.rs` and T8's new
`account.rs` tests. A test with a fake store runs on both systems.

**The pins, before anything moves (T1).** Each one must pass on `main` before any code moves:
- the bytes of `ingest_yaml` for five plans: zyBooks alone, with and without mappings; VHL alone; both; neither. This is
  the whole file, comment lines included;
- the run steps for a vault with coursework and for one without. The pin injects its readers, as
  `main_with_sources_on`'s own tests do, so it reads no credential store and holds on both systems;
- the names in the cloud request, for both rows;
- `coursework-discover`'s output bytes with no targets. This pin is `#[cfg(windows)]`: off Windows, today's stub answers
  differently even with no targets (`coursework.rs:1678-1689`). T4b adds the off-Windows twin with D7.4's new bytes, in
  a commit that says why;
- `FEEDS`, in order;
- `redact`'s output for each row, on one sample config.

**The table (D1, D2).** `engine/tests/site_table.rs`, as D2 lists it. Also:
- `config_block` equals the T1 pins, for both rows, with and without mappings and ignore codes;
- the adapter from setup's plan to table rows gives today's blocks;
- in `rules.rs`'s tests: `FEEDS` is `blackboard` followed by the table's rows with `feed_owns_notes`, in table order
  (D1.2).

**The VHL base check (D2.1).** In `coursework.rs`'s tests, each with a listener on `127.0.0.1:0` that counts the
connections it gets:
- a `base_url` on that listener is refused by the local path, the account's path and discovery, with the named line,
  and the listener sees no connection;
- the check refuses `http://`, a port other than 443, userinfo, an IP literal, a non-ASCII host and a host that only
  ends with `vhlcentral.com` (`evilvhlcentral.com`); it accepts the default and an unset `base_url`;
- the credential is not read when the check refuses (a fake store records reads);
- a 307 reply to the sign-in post is a failure, and no second request carries the body. The test calls
  `vhl::login_and_fetch_dashboard` (`vhl.rs:589-618`, public, so `vhl.rs` is not edited) with its default opener, against
  a listener that serves the login form and answers the post with a 307 to a second path. The result is `Failed`, and
  the listener sees no request after the post. It calls the reader directly because D2.1's check would refuse the
  listener's `http://127.0.0.1` base.

**Add a source (D4).**
- The new block goes into a config that has a `coursework:` block with the other site in it. Every byte outside the
  inserted lines is unchanged, and a CRLF file stays CRLF.
- A comment and a blank line after the `coursework:` block, above the next top-level key, stay above that key.
- `coursework: {}` becomes `coursework:` with the block under it; `coursework: x` is refused, and nothing is written.
- A config with no `coursework:` block gains the comment lines, `coursework:` and the block, at the end of the file,
  including a file with no final newline.
- On Windows, an LF config comes back CRLF with the same text, as `write_mapping` does today. The test says so, so
  nobody mistakes it for a regression.
- An unknown id, or a row without a `login`, is refused and nothing is written.
- If the block already exists, the answer is "nothing written" and the file's bytes are identical.
- After Add, `write_mapping` maps a book in the new block (the round trip).
- The app refuses while a slot is running and writes nothing (the `running` flag held).
- The app refuses while the vault is signed out, and writes nothing (D4.5).
- On an existing block whose target fails D3.3's guard, Add refuses and writes nothing.
- The app writes the login before the block.

**The guard (D3.3).** `credentials::is_own_login_target` is pure and tested on both systems. It accepts
`knowlu/<a profile id>/<id>` for a row's own block, another profile's id included. It refuses each of: a target outside
`knowlu/`, such as `git:https://github.com`; two parts or four; a middle part that fails `is_profile_id`; a last part
that is not the block's id; a target ending in `/session`; the vault's own session target.

**Sign in again (D3).**
- It refuses, and writes nothing, for each of:
  - an unknown id;
  - a row without a login;
  - no block;
  - an empty target;
  - each refusal of the guard above, checked through the command with a fake store that records writes, so no real
    entry is ever at risk.
- It writes to the configured target even when that is not the derived one. The test uses a generated test id.
- The page's reply never holds the secret: the reply is scanned for it.
- The tests that touch the real Credential Manager hold the file's `CREDMAN_LOCK`, use a generated test id, clean up with
  a `Drop` guard (CLAUDE.md; `app/tests/account.rs`) and are `#[cfg(windows)]`.

**The signal (D5).**
- The raise, clear or do-nothing rule is checked for every row of D5.3's table, as a pure function over `RowOutcome`.
- The two reductions: the credential store's `NotFound` and `Blob` become `NoLogin`, its "no store" becomes `NoStore`,
  and its other errors `Failed`; a reader's `NotLoggedIn` becomes `Refused`, `Failed` stays `Failed`, `Ok` is `Read`.
  The warning lines for `NoLogin` and `NoStore` are byte-identical to today's `fetch failed (...)` lines.
- `zybooks::signin` answers `{"success": false}` with `NotLoggedIn` and the same message, and still never names the
  password (the test at `zybooks.rs:1277-1289`, changed); a transport error and a reply with no token stay `Failed`.
- One run through `main_with_sources_on` with injected readers (the local path) covers:
  - raise on a missing login and on a refused sign-in;
  - raising twice leaves one item;
  - clear after a good read;
  - another device's item is never cleared;
  - nothing in a dry run.
- **The account's path, which every student takes.** One run through `main_with_sources_on` with no injected readers,
  a vault with `config/cloud.yaml` and an enabled zyBooks block, and a fake credential store that holds a session but
  no zyBooks login. The run
  takes `collect_cloud`, the outcome is `NoLogin`, and this computer's `login:zybooks:<device>` item is raised. The
  vault's `api_base` is a `127.0.0.1:0` listener that must see no connection: no source was fetched, so nothing is
  posted, and no vendor is reached.
- **One function.** A test with a recording `apply_login_signal` seam, or the plan's equivalent, shows that both
  `collect` and `collect_cloud` hand it their outcomes, and that nothing else in the run opens or closes a `login:` item.
- `is_source_issue("heads-up", "login:zybooks:PC-1")` is true, and the same key as a `notice` is false. This extends
  `source_issues.rs:115-123`.
- The surface puts a `login:` item in `issues_panel.sources` and not in "good to know". `surface_oracle.rs` passes
  unchanged.
- A device name with a space and a colon round-trips through `close_key`.
- The item's title names the site and the computer, and its body's first line is a whole sentence (D5.4).

**The read command (D6).** `sites::status` is tested for:
- no block;
- a block with `enabled: false`;
- a block with a quoted `"false"`, which reads as on (`coursework.rs:3359-3366`, a preserved defect);
- a login saved;
- this computer's item open;
- another computer's item open;
- the classes a row maps to.

**The credential interface (D7).**
- Windows: write, read, exists and delete round-trip through the interface (serialised, as above).
- Every Windows error message is unchanged. `wincred.rs`'s tests pass untouched.
- Off Windows, behind `cfg(not(windows))`, so they run on the macOS job: the stub answers as D7.4 says, its error is
  not `NotFound`, and a coursework run with an enabled site gives D7.4's one line per site and raises no `login:` item.

**Delete my data (D11).** These touch the real Credential Manager, so they hold `app/tests/account.rs`'s `CREDMAN_LOCK`
(`:204`), use generated ids and are `#[cfg(windows)]`.
- A restored vault: the config names another profile's targets. Both those and this profile's derived targets are gone
  afterwards.
- The guard (D3.3) keeps each of these: a target outside `knowlu/`; one whose middle part is not a profile id; one whose
  last part is not its block's id; the session target. Each kept entry is one the test itself writes under a generated
  name and removes afterwards, never a real entry of another app.
- An unreadable config: the derived targets still go, and nothing panics.
- The existing tests at `account.rs:934`, `:1079` and `:2794` pass, with only their call changed if the signature is.

**The handler lists (D3.1).** A `handler_lists.rs` test: the three commands are in the console list and not the setup
list. `ui_shell.rs`'s console count rises by three.

**The seams (D8, D9, D10).**
- `app_data_base` is pure. It is tested for Windows, macOS and another system, each with the variable set, empty and
  unset.
- The spawned-binary gate test is kept for Windows, and gets a macOS twin that sets `HOME` (D8.2).
- The engine's file name and the placeholder's name are tested for a Windows target and a macOS target.
- `bundle_config.rs`'s pins pass unchanged; its PowerShell parse test runs on Windows only (D9.1, D10).
- On the macOS job, `app/tests/{account,onboarding,scheduler,sources}.rs` compile, with the lock's include and static
  gated (D10).
- The comment pin from T1 changes with D9.2, in a commit that says why.
- `workflows.rs` pins the macOS job's workspace commands, and the docs-only test lists it (D10).

**The pages (D3.6, D6).**
- `ui_shell.rs`'s guard allows `src-login-pass` in `js/carried/sources.js` and nowhere else. `ui_wizard.rs`'s count of two
  is unchanged.
- Static checks in `ui_shell.rs`'s style:
  - Settings asks the new command and builds one row per entry;
  - the class page hides its Sources row when no row maps to the class;
  - no password field is built any other way;
  - Sign in again, Add and the login panel's Save each carry `data-start`, so `ui_account_privacy.rs`'s two owed-lock
    tests (`:295-310`, `:317-344`) cover them (D3.6);
  - the login panel's line about where the login is kept does not name Windows (D3.6).
- **No site has two rows** (D6.2), in `app/tests/ui_settings.rs`, which v0.4.3's T13 writes and T9a changes:
  `sources.js` draws no v0.4.3 plain row for an id the site table has, so zyBooks and VHL each get exactly one row in
  every state of D6.2, and v0.4.3's calendar-feed and LMS-feed rows are still drawn. v0.4.3's check that its new rows
  carry no control is narrowed to those rows that remain.

**Always.** `cargo build --workspace` and `cargo test --workspace` pass with zero warnings, on Windows and, once D10
lands, on macOS. The three tests ignored by design stay ignored.

## 5. The live proof

Roadmap 5.10 (`:1267-1268`) sets it. The main session runs it against staging, in a scratch profile on a scratch vault
(`scripts\scratch-vault.ps1`). It is driven through the page's DOM only: no keyboard or mouse input, and screenshots by
window handle. It uses the zyBooks and VHL test logins the main session already holds for live proofs. No subagent holds
a session.

**A fresh account, used only for this proof.** Step 6 runs Delete my data, which deletes the account itself
(`delete_account`, `app/src/account.rs:1948-1951`), not only this computer's data. So the scratch profile signs in to a
fresh, plus-addressed staging account, started on a test-mode trial for this proof alone, and step 6 deletes that
account. The standing staging account that other proofs use is never signed in to the scratch profile.

1. **Make a scratch vault with zyBooks connected at setup.** Settings → Sources shows zyBooks as connected and working.
2. **Break the login.** Use Sign in again with a wrong password. The check reports that zyBooks did not let Knowlu in.
   Run a slot: the run's `zybooks` step is WARN with a `session invalid` line (D5.3). Settings → Sources shows "zyBooks
   needs you to sign in again on <this computer>", both on the zyBooks row, with Sign in again in red, and in its issues
   list. The shell's Status dot is red and its list has the same title.
3. **Sign in again with the right login.** The check says zyBooks let Knowlu in and how many books it sees. Run the next
   slot: the step is `ok`, the heads-up is closed, and the items are there.
4. **Add a second site after setup.** Settings → Sources → VHL → Add, with a VHL login.
   - `config/ingest.yaml` differs from before only by the inserted VHL block. The main session compares the file's bytes
     before and after.
   - The next slot runs a `vhl` step and files a mapping card for the section.
   - Answering it makes the slot after that write the mapping, and the VHL items arrive.
5. **The class page.** The mapped class shows its Sources row with zyBooks and VHL, and each one's state.
6. **Delete my data** on the scratch profile, which deletes the fresh account of this proof. Both of the scratch
   profile's logins are gone from Credential Manager, and the main session's own test logins, under targets that are
   not a profile's (D3.3), are still there. The main session checks this by target name only, never reading a secret.
   Then it cleans up: the profile, the vault, any credentials left and the autostart entry.

The PR says what was run and what was seen. The Mac seams change nothing a student can see, and their PR says so. Its
proof is the macOS job going green and then being made required.

## 6. Tasks

Agents, models and efforts follow the 2026-12-01 map, under which nothing delegated runs on Fable. The plan itself is
`planner`'s (Opus 5.5, xhigh).
- `implementer` runs on Opus 5.5 at medium.
- `test-writer` and `console-ui` run on Opus 5.5 at high.
- `contract-engineer` runs on Opus 5.5 at xhigh.
- `reviewer` reviews every task by those agents, on Opus 5.5 at high.
- `contract-reviewer` reviews every contract-list diff and the credential-path tasks, on Opus 5.5 at xhigh.
- `integrator` runs the merge train, on Opus 5.5 at high.
- `docs-keeper` runs on Sonnet 5.5 at high.

No task needs code over about 40 lines written out in the plan.

| Task | Agent | Files | What, and why this agent |
|---|---|---|---|
| **T1** pins | `test-writer` | `app/tests/scaffold.rs`; new `engine/tests/coursework_names.rs`; `engine/src/coursework.rs`'s test module, for the cloud request's names only, because `coursework_request` is `pub(crate)` (`coursework.rs:945`) while `redact` is `pub` (`:846`) | §4's pins of today's behaviour. Tests only, and they must pass on `main` unchanged. The discovery-bytes pin is `#[cfg(windows)]` and the run-step pin injects its readers, so the macOS engine job stays green (§4) |
| **T2** the table | `implementer` | new `engine/src/sites.rs`; `engine/src/lib.rs` (one `mod` line); new `engine/tests/site_table.rs` | D1 and D2, `config_block` (D1.3), the empty `routes` type, and the host-pattern matcher D2.1 uses. A specified feature, checked by tests. If Quinn adds `site_table.rs` to the contract list first (§8 Q1), that file is `contract-engineer`'s |
| **T3** the engine reads the table | `implementer` | `engine/src/coursework.rs`; `engine/src/mailreconcile/rules.rs` (one new test only) | D1.2's engine rows, the VHL base check (D2.1) on the three calls with its `127.0.0.1:0` tests, and the `FEEDS` test. A refactor that T1's pins hold in place, plus one new refusal |
| **T4a** the credential interface | `contract-engineer` | new `engine/src/credstore.rs`; `engine/src/wincred.rs`; `engine/src/lib.rs` (one `mod` line); `app/src/credentials.rs`; `app/src/lib.rs` (line 6 only: the module's `#[cfg(windows)]` goes) | D7 items 1, 2, 4 and 5: the trait, the Windows store and the stub; and D3.3's guard, `credentials::is_own_login_target`, with its tests. Contract-list files. Reviewed by `contract-reviewer`. **Starts only when Draft A is signed, or Quinn answers §8 Q2 yes** |
| **T4b** the engine's callers onto it | `implementer` | `engine/src/coursework.rs`; `engine/src/cloudmodel.rs`; `engine/src/zybooks.rs` (one attribute, `:737`) | D7 item 3: the callers on the trait, the store passed as an argument, the stubs gone, and the off-Windows discovery pin with D7.4's bytes. Off the list, but on the credential path, so `contract-reviewer` reviews it too |
| **T5** the signal and the block writer | `implementer` | `engine/src/source_issues.rs`; `engine/src/coursework.rs`; `engine/src/sites.rs` (`status`, `apply_login_signal`); `engine/src/zybooks.rs` (the refused sign-in's class, `:668-672`, and its test, `:1277-1289`) | D4.2 to D4.3, D5 (the two new `SourceError` variants, `RowOutcome`, both paths' reductions, the account-path test) and D6.1's engine half. Starts after §7 items 17 and 18 are settled |
| **T6** setup reads the table | `implementer` | `app/src/scaffold.rs`; `app/src/onboarding.rs` | D1.2's setup rows, the adapter (D1.5), `onboarding.rs:1031` onto the interface |
| **T7** the console commands | `implementer` | new `app/src/sources.rs`; `app/src/lib.rs` (one `mod` line); `app/src/main.rs` (the console list, `:270`); new `app/tests/sources.rs`, Windows-gated from the start (§4); `app/tests/handler_lists.rs`; `app/tests/ui_shell.rs` (the console count at `:300` only) | D3 and D4.1, D4.4, D4.5's signed-out refusal, D6.1's command; all three commands async. The plan recounts the handler lists. `sources.rs` saves logins, so `contract-reviewer` reviews it as well as `reviewer` |
| **T8** `account.rs`'s turn | `contract-engineer` | `app/src/account.rs`; `app/tests/account.rs` | D11 items 1 and 2, with D3.3's guard, and item 3 if Draft A is signed, with §4's Delete my data tests, Windows-gated from the start. Contract-list file. Reviewed by `contract-reviewer` |
| **T9a** the pages | `console-ui` | `app/static/js/carried/sources.js`; `app/static/js/pages/class.js`; `app/tests/ui_settings.rs` (v0.4.3 T13's row check, §4); `app/static/css/settings.css` and `app/static/css/classes.css` only if a rule is missing | D3.6's panel, with its line about where the login is kept and its start controls under the owed lock, D6.2 and D6.3. Each site-table row replaces v0.4.3 T13's plain row with the same id, and §4's check holds one row per site (D6.2). The rows reuse `.st-row` (`settings.css:23`) with the logo column `.st-src` (`mail.css:2-8`), and the class page's source line `.cp-gsrc` (`classes.css:155`). Pages call commands through `KnowluData.call` (`sources.js:75`), so `data.js` does not change |
| **T9b** the password-field guard | `test-writer` | `app/tests/ui_shell.rs` | D3.6's widening, plus §4's page checks. Only after Draft C is signed *(Changed 2026-12-02: no longer; built on Quinn's rulings, Draft C signed in the pre-pilot pass)* |
| **T10a** the Mac seams in contract files | `contract-engineer` | `engine/src/entitle.rs`; `engine/tests/entitlement_gate.rs` | D8.1 and D8.2. Only after Draft A is signed *(Changed 2026-12-02: no longer, read under Quinn's answer at the top)* |
| **T10b** the Mac seams elsewhere | `implementer` | `app/src/state.rs`; `app/src/main.rs` (`:124`); `app/src/commands.rs` (the message at `:702-706`); `app/src/report.rs`; `app/src/tray.rs`; `app/src/scheduler.rs`; `app/build.rs`; the six engine-path lines in D9.1 (`app/tests/{onboarding,registrar,scheduler,week}.rs`); `app/src/scaffold.rs` and `app/tests/scaffold.rs` (D9.2's lines and pin) | D8.3, D9. Only after Draft A is signed *(Changed 2026-12-02: no longer, read under Quinn's answer at the top)* |
| **T10c** the macOS job | `implementer` | `.github/workflows/ci.yml`; `engine/tests/workflows.rs`; `cfg(windows)` on the Credential Manager tests, the `credman_lock` include and the `CREDMAN_LOCK` static in `app/tests/{account,onboarding,scheduler}.rs`; `app/tests/bundle_config.rs` (the PowerShell test, `:91-110`); `app/tests/sources.rs` (checked; edited only if the first run finds a gap) | D10, with its stop rules. Only after Draft A is signed *(Changed 2026-12-02: no longer; Quinn's answer names T10c)* and v0.4.3's T16 has put the job on `main`, in whichever release carries T16 (below, "If v0.4.3's T15 or T16 slips"). Turning "required" on is the main session's, with Quinn's go |
| **T11** the reference docs | `docs-keeper` | `docs/reference/app.md` (the new console commands, recounted by script); `docs/reference/engine-commands.md` (coursework's `login:` items); `HANDOFF.md` | Last, after the merges |
| **Live proof** | main session | none | §5 |

**What can be built at once.**

| Wave | Tasks | Notes |
|---|---|---|
| 1 | T1 | Alone. It is the floor everything else stands on |
| 2 | T2, and T4a once Draft A is signed or §8 Q2 is answered yes *(Changed 2026-12-02: Q2 is answered yes)* | In parallel. They share only `engine/src/lib.rs`, one line each, which `integrator` merges |
| 3 | T3 (after T1, T2) and T6 (after T2, T4a) | In parallel. Their files do not overlap |
| 4 | T4b (after T3, T4a), then T5 (after §7 items 17 and 18) | `coursework.rs` and `zybooks.rs` take one task at a time |
| 5 | T7 (after T4a, T5, T6, and v0.4.3's T12) and T8 (after T2, T4a, and v0.4.2's two `account.rs` changes) | In parallel. Their files do not overlap |
| 6 | T9a (after T7 and v0.4.3's T4 and T13, and after v0.4.3's T15 only if T15 merges first), then T9b (after T7 and Draft C) *(Changed 2026-12-02: not after Draft C's signature)* | Where T15 lands: "If v0.4.3's T15 or T16 slips", below |
| held *(Changed 2026-12-02: no longer held for Draft A's signature)* | T10a, T10b, T10c (after Draft A); T10b after T6, T7 and v0.4.3's T12; T10c after T8, T10b and v0.4.3's T16, wherever T16 lands | |
| last | T11, then the live proof | |

**Files that force an order.** v0.4.3's file list is its note's task table and the file tables of its three plans
(`2026-12-01-v043-shown-design.md` §2; the T-04, F-23 and M-03 plans; worktree `v043-note`, all r2). It touches none of
`coursework.rs`, `onboarding.rs`, `scaffold.rs` or `account.rs`, and adds no module to either crate's `lib.rs`.
- `engine/src/coursework.rs`: T1 (the request pin), then T3, T4b, T5.
- `engine/src/sites.rs`: T2, then T5.
- `engine/src/zybooks.rs`: T4b (one attribute), then T5 (one branch and its test).
- `app/src/lib.rs`: T4a (line 6), then T7 (one `mod` line).
- `app/tests/sources.rs`: T7, then T10c.
- `app/src/account.rs`: v0.4.2's B2 T4, then C1, then T8, then v0.4.10's work (constraint 4).
- `app/tests/account.rs`: T8, then T10c.
- `app/src/scaffold.rs`: T6, then T10b, then v0.4.6's T-02 and T-03.
- `app/src/onboarding.rs`: T6, then v0.4.6's T-05.
- `app/src/main.rs`: v0.4.3's T12 (five commands in the console list, `:270`), then T7, then T10b (`:124`).
- `app/src/commands.rs`: v0.4.3's T12, then T15, wherever it lands, then T10b. T15 adds one call in
  `set_fields_inner` (`commands.rs:213-233`; the T-04 plan, item 3) and T10b rewords one message (`:702-706`), so
  whichever lands second rebases on the other.
- `app/tests/ui_shell.rs`: v0.4.3's T12 moves the count at `:300` for its five new console commands (v0.4.3's task
  table, T12), then T7's count, then T9b's guard, then Draft C's own change at v0.4.13.
- `app/tests/{onboarding,scheduler}.rs`: T10b, then T10c.
- `app/static/js/carried/sources.js`: v0.4.3's T13, then T9a, then v0.4.6's T-05.
- `app/tests/ui_settings.rs`: v0.4.3's T13, then T9a.
- `app/static/js/pages/class.js`: v0.4.3's T4, then v0.4.3's T15 if it merges first, then T9a. A T15 that lands after
  v0.4.4 rebases on T9a.
- `.github/workflows/ci.yml` and `engine/tests/workflows.rs`: v0.4.3's T16 (its job), wherever it lands, then T10c.

**If v0.4.3's T15 or T16 slips.** v0.4.3 r2 lets T15 (End this class) wait for Draft D and T16 (the macOS engine job)
wait for Draft A (its §4, "Waits for a signature"). Its §4 now names where each rides if its signature comes after
v0.4.3's tag: T15 rides v0.4.4 if Draft D is signed and the T-04 plan reviewed before v0.4.4 tags, and otherwise
v0.4.6; T16 rides the first release to tag after Draft A is signed and the M-03 plan reviewed. *(Changed 2026-12-02: T16 no longer waits for Draft A's signature; the M-03 plan's one review still comes first.)* v0.4.4 holds that:
- **T16.** Only T10c waits for it. If Draft A is signed after v0.4.3 tags, T16 rides a later release, which may be
  v0.4.4's own train or the held Contract release of D12; there T16 merges first and T10c widens its job after. Nothing
  else in v0.4.4 waits: its tests are Windows-gated from the start (§4).
- **T15.** It touches two of v0.4.4's files.
  - `class.js`: T9a's place depends on it. If T15 merged in v0.4.3 or merges earlier in v0.4.4's train, T9a goes
    after it. If it lands after v0.4.4, T9a does not wait, and T15's control rebases on T9a's Sources row.
  - `commands.rs`: T15 adds one call in `set_fields_inner`. If it rides v0.4.4, the file has a third writer in the
    train, after v0.4.3's T12 and before or after T10b, which rewords only a message there ("Files that force an
    order").

  D6.3 reads a class by its slug, not by T15's `CourseEntry.id`, so nothing else rests on T15.

**Built and held before v0.4.3 tags.** T1 through T6 touch no page, not `main.rs` and not `account.rs`, and v0.4.3 r2
touches none of their files. That includes T4a's line in `app/src/lib.rs`: v0.4.3 adds no module there (above). So
T1 to T3 can be built now; T4a to T6 once Draft A is signed or Q2 is answered yes *(Changed 2026-12-02: Q2 is answered yes)*. Each is built on a branch and held
until v0.4.3 has tagged and rebased after it, so v0.4.3 ships nothing of v0.4.4's. T1 alone may merge early, since it
only adds tests of today's behaviour. T7 waits on T5 and on v0.4.3's T12. T8 waits on v0.4.2's `account.rs` work. T9a waits on v0.4.3's page tasks.

## 7. Unverified, and the check that settles each

Items marked **settled** were open in the first pass and are closed by a reading cited here; they stay numbered so the
review can follow them.

1. **Settled: where F-17 keeps each source's last read time.** v0.4.3's note computes it in `runs::source_reads` behind
   a read-only command (D6.1; its D4, r2, after its review r1).
2. **Settled: which of this spec's files v0.4.3 touches.** `sources.js`, `settings.js`, `class.js`, `main.rs:270`,
   `commands.rs`, `ui_shell.rs`'s count (its T12) and `ui_settings.rs` (its T13). It does not touch `coursework.rs`,
   `onboarding.rs`, `scaffold.rs` or `account.rs`, and adds no module to either `lib.rs` (its r2 task table and its three
   plans; §6, "Files that force an order").
3. **Settled: the shape of v0.4.3's macOS job.** Its plan, r2, names it `test-macos` and gives its shape (D10). What its
   first run fails on is not a reading; D10's stop rules handle it, and item 4 is the app's half. When it reaches
   `main` depends on Draft A's signature (§6, "If v0.4.3's T15 or T16 slips"). *(Changed 2026-12-02: it does not; see the paragraph at the top.)*
4. **Whether the app compiles on macOS once D7 and D8.3 are done.** That covers other ungated Windows calls, and
   `tauri`'s `x11` and `dbus` features on macOS (`app/Cargo.toml`). *Check:* the macOS job's first app build (D10's stop
   rules).
5. **Whether the bundled engine sits beside the app's binary on a Mac**, so `engine_exe` finds it (D9.1). *Check:* the
   spike's debug build (`:1057`).
6. **Settled: a slot that comes due during Add's hold runs at the next tick** (`scheduler.rs:1200-1205`, `:1226`; D4.4).
7. **Settled: `redact` is `pub` (`coursework.rs:846`) and `coursework_request` is `pub(crate)` (`:945`).** So T1's
   request pin lives in `coursework.rs`'s test module.
8. **Whether a computer restored from the account gets a `coursework` block in its config** (D5.2's restored-computer
   case). `config/` never syncs, so an account restore gets its config from setup on that computer. A backup restore
   copies the old config whole (D11). *Check:* one scratch restore of each kind.
9. **That the console's profile id equals the one in an app-made vault's targets** (D4.1). For a restored or moved vault
   it does not (D11). *Check:* in the live proof, compare `config/ingest.yaml`'s `credential_target` with
   `profiles.json`'s id.
10. **Whether the engine can read a Keychain item the app wrote, with no prompt** (D7.6). *Check:* the spike's Keychain
    half, on a signed build (`:1058`).
11. **That B2 ships as drafted** (D13). *Check:* the signed text at v0.4.2's tag.
12. **Settled: `app/tests/bundle_config.rs` never pins the `.exe`** (`:119-138`), so its pins do not change (D9.1). Its
    PowerShell parse test (`:91-110`) is gated to Windows in T10c (D10).
13. **Settled: two tests read the handler lists** (`app/tests/ui_shell.rs:296-308`, `app/tests/handler_lists.rs`). No test
    names `store_credentials` (D3.1).
14. **Settled: the stylesheets** are `settings.css`, `mail.css` and `classes.css` (T9a).
15. **What a Mac's `device_name()` answers** for an app opened from the Finder (D5.6). *Check:* the spike's debug build;
    v0.4.23 settles a name before a Mac ships.
16. **Settled: the guard can be copied.** `hold_for_install` takes `&Scheduler` and uses `scheduler::lock` and
    `Scheduler.running`, both reachable across the crate (`updates.rs:114-124`). `sources.rs` copies its ten lines
    rather than calling it, so Add's hold does not change meaning if the install's ever does (D4.4).
17. **How zyBooks answers a wrong password** (D5.3). The code and its test assume a reply of `success: false`
    (`zybooks.rs:668-672`, `:1277-1289`), and the message says "bad credentials or SSO-only account". If zyBooks answers
    with an HTTP error status instead, `ureq` makes that an error (`default_send`, `zybooks.rs:487-512`) and
    `open_json` makes it `Failed` (`:589-598`), so a changed password would raise nothing. *Check, before T5 starts:*
    the main session saves a wrong password under a scratch profile's zyBooks target and runs `knowlu-engine
    coursework-discover --zybooks-target <that target>` once. An error line `zybooks: zybooks signin rejected (...)`
    settles it. A line that names an HTTP status means T5 also classifies that status of the sign-in request as
    `Refused`, and the plan says how before T5 is built.
18. **How VHL answers a wrong password** (D5.4). The code's own reading is that the page after a refused sign-in has no
    schools list, which is `NotLoggedIn` (`vhl.rs:509-515`, "login rejected, or the form/page shape changed"). An HTTP
    error status would be `Failed` instead (`vhl.rs:607`). *Check:* the same one-time discovery run with a wrong VHL
    password, before T5; the same rule as item 17 applies.

## Review r1: what was done

The review is `docs/reports/2026-12-01-v044-review.md`. The fact-check's items are numbered here in the order it gave
them: W1-W8 for what it found wrong, G1-G10 for what it found missing. Every item was applied; none was found wrong.

- **I1** Applied. D5.3 decides the carrier: both paths reduce each row to a `RowOutcome`; `SourceError` gains `NoLogin`
  and `NoStore`; one function, `sites::apply_login_signal`, raises and clears. D7.3 makes the store an argument. §4 adds
  the account-path test with a fake store and a no-connection listener, and the one-function test. T5 carries both.
- **I2** Applied. D3.3 states one guard, `credentials::is_own_login_target`, for every write and delete of a
  config-named target; D4.1 and D11 call it. §4 tests each refusal. T4a writes it.
- **I3** Applied, with the check (recommended). New D2.1: the run's two paths and discovery refuse a `base_url` outside
  the row's hosts, before the credential is read, with a named line. D13 now rests sentence c on that check. §4 tests it
  with a `127.0.0.1:0` listener; T3 builds it. D2 rule 1 cites it.
- **I4** Applied. D5.2 lists the four differences from C5 (key, kind, target written, who closes) and says that under
  the relay's pause Sign in again must close or un-pause this computer's item. D3.5 points there. Q6 recommends Draft E
  record all four.
- **I5** Applied. §5 now uses a fresh, plus-addressed staging account on a test-mode trial, deleted in step 6; the
  standing account is never signed in to the scratch profile.
- **I6** Applied. D2 rule 3 is Lane only when the route sends off the device no kind of data the privacy page does not
  already name for that row's kind of site; otherwise Contract.
- **M1** Applied. T4a's files include `app/src/lib.rs` (line 6); "Files that force an order" has T4a, then T7.
- **M2** Applied. §4 opens with "Windows-only from the start"; T1's discovery pin is `#[cfg(windows)]` and its run-step
  pin injects readers; T4b adds the off-Windows discovery twin; T10c's list names `app/tests/sources.rs`.
- **M3** Applied. The VHL row cites `coursework.rs:795`, `:1096`, `:1664` for `www`, and says `m3a` is there because the
  page links to it (`vhl.rs:616-617`). `vhl.rs:637` is gone.
- **M4** Applied. D1.5 no longer says "the one place"; Q5 lists every place a name still picks a site, each tied to the
  closed reader set or to setup.
- **M5** Applied. D1.3 says `config_block`'s quoting is a byte-pinned port, why `to_literal` is not used, and that
  `yamlemit` stays the one emitter.
- **M6** Applied. T4a's row and wave 2 say "Draft A signed, or Q2 answered yes"; Q2 says T4a waits.
- **M7** Applied. D4.5 says a signed-out vault takes the local path; Add refuses while signed out, by the run's own test
  (`cloudmodel::resolve`). §4 tests it; T7 builds it.
- **M8** Applied. D3.1: the three commands are `#[tauri::command(async)]`.
- **W1** Applied. A refused zyBooks sign-in is `Failed` today (`zybooks.rs:661-672`). D5.3 changes that one branch to
  `NotLoggedIn`, with its reason and its effects; D14, §3 item 14, §4, §5 step 2 and T5 follow. §7 items 17 and 18 check,
  before T5, how each site answers a wrong password.
- **W2** Applied. The hosts are now the relay's rows exactly: zyBooks `*.zybooks.com`, with `learn.zybooks.com` named as
  a header value only; VHL cited as in M3. D2's test bullet checks the hosts the readers send to, from code.
- **W3** Applied. D5.4 now says Settings draws the title and the first line and the Status list the title alone; the
  title names the site and the computer.
- **W4** Applied. §1, D5.1 and §5 name Settings → Sources and the Status list; no page called Today draws these items.
- **W5** Applied. D1.1 is split: strings produced from `id`, and strings the parsers write, which the table test checks
  against `id` and which D14 leaves alone.
- **W6** Applied. The `routes` row quotes `:941` verbatim.
- **W7** Applied. §1 cites `VISION.md:183`.
- **W8** Applied. D11 cites `commands.rs:442-443` for the backup and `onboarding.rs:840-848` (`copy_tree`, `:845`) for
  the restore.
- **G1** Applied. D5.3 says the outcome is the device's on both paths; the server's parse is not read; a fetched page
  that does not parse raises on the local path only and is v0.4.5's to show on the account's path.
- **G2** Applied. The zyBooks host now matches C5; D5.2 names C5's Settings → Logins and says Settings → Sources is that
  screen.
- **G3** Applied. D5.4: the title names the computer, and the Status dot stays red for another computer's item. Q8
  puts the trade-off to Quinn.
- **G4** Applied. D3.6: Sign in again, Add and Save are start controls under the owed lock; §3 item 15 and §4 check it.
- **G5** Applied. D10 and T10c gate the `credman_lock` include, the static and the guard struct in each file; the
  support file is not edited.
- **G6** Applied. D9.1, D10, T10c and §4 gate `bundle_config.rs`'s PowerShell test to Windows.
- **G7** Applied, with M1.
- **G8** Applied, with M5.
- **G9** Applied. D1.2 adds `rows_from_discovery` and the completion sentences; `FEEDS` stays a const with a test
  against the table, so its type and tests do not change; T3 names the one new test. Q5 lists them.
- **G10** Applied. D9.2 keeps the wizard's line, with the reason; D3.6 gives Settings' line without Windows, from the
  wizard's words and B2's.

### Cross-document read

A read across v0.4.3 r2, v0.4.6, Draft D and the M-03 plan r2 found six places this spec should change. Each was applied.
- **The calendar halves (v0.4.6's §5 Q3).** D4.6 now splits them: the school's feed to v0.4.6 (its D5.1 step 5), a
  personal calendar link to v0.4.8, the Calendar release, which can reuse v0.4.6's command for `calendar_ics`. §8 Q4 is no
  longer a question; its number stays. D14 follows. Quinn is asked once, at v0.4.6's §5 Q3, which should name v0.4.8.
- **Two rows for one site (v0.4.3's T13).** D6.2 and T9a say each site-table row replaces v0.4.3 T13's plain row with the
  same id. §4 adds the check that no site has two rows, in `app/tests/ui_settings.rs`, which joins T9a's files and the
  order list.
- **A late signature (v0.4.3's T15, T16).** §4's first paragraph, wave 6, the held row, T10c and the `class.js` and
  `ci.yml` order lines are now conditional, and §6 gains "If v0.4.3's T15 or T16 slips". v0.4.3's §4 still names no
  release for either; that change is v0.4.3's.
- **Ruling 18's words.** D3.5 labels the quote as the controller's record of ruling 18, unsigned until Draft D, with
  Quinn's own words; D4.6 says "Draft D, if signed, lifts that".
- **The macOS image.** D10 decides: `test-macos` keeps `macos-latest` when it becomes required, with the reasons and the
  cost, and is not pinned as `cloud-rls` is.
- **v0.4.3 read at r1.** D6.1 cites v0.4.3 r2's D4 (`:123-164`); D10 cites the M-03 plan r2; the `ui_shell.rs` remark is
  gone (r2's T12 names it, `:336`); the `lib.rs` question is closed (v0.4.3 adds no module); §7 items 1 to 3 are settled.

## Re-review: what was done

The re-review is `docs/reports/2026-12-01-v044-re-review.md`, verdict PASS. It closed I1 to I6, M1 to M8 and the six
cross-document changes, and found four minor problems. Each was applied as worded, except the one part of N2 said
below. Nothing else was changed for them.

- **N1** Applied. §6, "Built and held before v0.4.3 tags": T1 to T3 can be built now; T4a to T6 once Draft A is signed
  or Q2 is answered yes.
- **N2** Applied. The review status line and the citations line give the base: written against `d550ea45`, with
  `origin/main` now at `64e6b302`, and the plan re-cites every line against the base it is cut from. D3.1 drops "72
  today". §6's `ui_shell.rs` line cites v0.4.3's T12 by number, not by line. *Not applied:* the re-review says
  `pub mod open_folder;` shifts T4a's line 6 of `app/src/lib.rs`. In each v0.4.2 branch that adds it (worktrees
  `v042-open-folder`, `v042-console`, `v042-done`) it sits at line 15, after `#[cfg(windows)] pub mod credentials;`,
  which stays at line 6. T4a's row names the line by what it holds in any case.
- **N3** Applied. D2.1 cites `ureq` 3.4.0's rule, read in its source and in `ureq-proto` 0.6.1, the version
  `Cargo.lock` pins (`:5035-5036`). §4 adds the 307 test. D13 answers B2's check in full.
- **N4** Applied. The `commands.rs` order line adds "then T15, wherever it lands", and the paragraph on slipped tasks
  names `commands.rs` beside `class.js`. That paragraph also reports where v0.4.3's §4 now sends T15 and T16, which the
  re-review left for v0.4.3 to name. v0.4.4's holds are unchanged.
- **Draft A's C3.** D4.2 quotes C3 as Draft A reads now, after its own re-review, which asked this spec to quote the
  new words.
- **Agents.** §6's list follows the 2026-12-01 map: `implementer` on Opus 5.5 at medium, `docs-keeper` on Sonnet 5.5
  at high. The other agents named were already on it.
- **For Quinn.** The re-review's nine decisions are §8's questions 1 to 9. Questions 1 to 8 keep their numbers,
  because Draft A cites Q2 and v0.4.6 cites Q4. Question 4 is listed again so the list is whole; it is v0.4.6's §5 Q3,
  asked once. Question 9, the signatures, is new. §8 now comes last.

## 8. Questions that are Quinn's

Each question has one recommendation and its reason. Questions 1 to 8 keep the numbers other documents cite; question
9 is new after the re-review.

1. **Two files onto the contract list: `engine/tests/site_table.rs` (D2) and `engine/src/credstore.rs` (D7).** This is
   an edit to CLAUDE.md, which is yours. **Recommend: yes, both.** *Why:* a change to where a password may go can then
   only be made through `contract-engineer`, while a row with no login stays Lane work.

   Quinn, 2026-12-02: "Yes, both (Recommended)"
2. **Build the credential interface before Draft A is signed (D12).** Draft A's §5 lists the interface among what its
   signature unlocks. Until you sign Draft A or answer yes, T4a does not start and everything after it waits (§6). The
   other Mac seams wait for Draft A either way, and ship as their own Contract release once you sign. **Recommend:
   yes.** *Why:* Sign in again, Add and the signal all build on it, and on Windows it changes no behaviour, so a "no"
   leaves every student-facing piece of v0.4.4 waiting on the Mac amendment.

   Quinn, 2026-12-02: "Yes (Recommended)"

   Changed 2026-12-02: no longer; see the status paragraph at the top.
3. **How Draft C words the password-field guard (D3.6).** Sign in again and Add need one password field in Settings,
   which widens one of the two tests Draft C names as signed text. v0.4.4 ships after Draft C's signature, as the
   roadmap plans (`:1136`). **Recommend:** Draft C describes the guard as "password fields only for homework-site
   logins in the site table: setup's two and Settings' one; never a school password". *Why:* without it, v0.4.4's
   widening contradicts Draft C's text on the day it is signed.

   Quinn, 2026-12-02: "Yes, those words (Recommended)"

   Changed 2026-12-02: no longer; see the status paragraph at the top.
4. **Where a personal calendar link after setup goes (D4.6).** This is v0.4.6's §5 Q3, asked there once; one answer
   settles both specs. The school's feed moves to v0.4.6 either way (its D5.1 step 5). **Recommend: v0.4.8, the
   Calendar release.** *Why:* no new term needs it, v0.4.6 has a fixed January deadline, and v0.4.8 can reuse v0.4.6's
   command.

   Quinn, 2026-12-02: "v0.4.8 (Recommended)" (answered as v0.4.6's §5 Q3)
5. **Approve as one exception the places where a site's name still picks a site (D1.4, D1.5).** Constraint 9 says
   every site comes from the table, never a branch on a name. These places still name zyBooks and VHL:
   - the setup wizard's two login panels and its plan's two flags (`wizard.js:81-82`; `onboarding.rs:466-467`, `:489`;
     `scaffold.rs:226-227`, `:236`);
   - `coursework-discover`'s two flags and setup's `discovery_argv` (`engine/src/main.rs:111-146`; `onboarding.rs:74-85`);
   - setup's reading of discovery's answer, `rows_from_discovery` (`onboarding.rs:32-59`);
   - the choice of reader: a row's `reader` names one of the two, and each reader has its own request payload and
     completion figures (`coursework.rs:930-937`, `:945-961`);
   - the completion evidence sentences (`completion.rs:82-91`);
   - the cloud's two parsers (`handler.ts:140-171`);
   - the parsers' `created_by` values and uid prefixes, and mail reconcile's `FEEDS`, which lists them. These are not
     read from the table; tests hold them equal to it (D1.1, D1.2).

   Everything else reads the table, and one test pins that the wizard offers only table rows. **Recommend: approve the
   whole list, ending when the relay replaces the readers and v0.5.0 replaces setup.** *Why:* every item exists because
   the two readers and setup are about to be replaced, so rebuilding any of them now would be done twice.

   Quinn, 2026-12-02: "Approve the list (Recommended)"
6. **What Draft E records about the relay (D5.2).** This spec differs from the signed relay spec in four ways: the key
   (`login:<site>:<computer>`), the kind (`heads-up`), the target Sign in again writes (the one the vault's settings
   file names, held to D3.3's guard), and who closes the item (the next run, not Sign in again). **Recommend:** Draft E
   records all four, and has Sign in again close or un-pause this computer's item once the relay pauses a site.
   *Why:* a paused site is never fetched, so without that the run never closes its item and the student is trapped in
   the loop R-C5-plan-4 forbids.

   Quinn, 2026-12-02: "Yes (Recommended)"
7. **Whether Delete my data also deletes the logins a vault's settings file names (D11).** A restored or moved vault
   names the old profile's logins, and after v0.4.4 Sign in again saves there. The cost: on one computer, the profile
   a backup came from loses a login it shares and shows "sign in again" at its next run. **Recommend: yes, under D3.3's
   guard** (only `knowlu/<profile>/<site>` names, never the account's sign-in). *Why:* otherwise a restored vault keeps
   a login after Delete my data, which breaks the privacy page's promise at `site/privacy.html:217`.

   Quinn, 2026-12-02: "Yes (Recommended)"
8. **Whether another computer's sign-in problem turns this computer's Status dot red (D5.4).** Sign-in items sync, so a
   broken login on a laptop shows a red dot on the desktop too, though the fix is on the laptop. The other choice, red
   only where the student can act, is a small change to the shell and the read command. **Recommend: keep it red.**
   *Why:* the title names the other computer, and a failure that shows only where it happened is the silent failure
   VISION forbids (`VISION.md:183`).

   Quinn, 2026-12-02: "Keep it red everywhere (Recommended)"
9. **The signatures this release waits on.** Draft A for the Mac seams (D12), and for T4a unless question 2 is yes;
   Draft C for Settings' password field (D3.6); Draft D only for the wording of ruling 18 (D3.5). **Recommend: sign
   Draft A and Draft C before v0.4.4's wave 2.** *Why:* Draft C gates the whole release (D12), and Draft A gates T10a to
   T10c.

   Put to Quinn, 2026-12-02, in these words: "v0.4.4's second wave waits on Draft A and on Draft C, which is not
   written yet. Have Draft C written now so you can sign both in time?"

   Quinn, 2026-12-02: "Yes, write Draft C now (Recommended)"

   Draft D was signed by Quinn on 2026-12-02. Draft A's questions 1, 2, 4 and 5 were answered as recommended the same
   day; its signature is pending one wording check.

   Then, asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in), given that Quinn had
   said that day to leave terms, privacy and wording until one pass before the pilot:

   Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass."

   *Changed 2026-12-02: what this question recommended, signing Draft A and Draft C before v0.4.4's wave 2, no longer
   holds. Both texts are written and signed in the pre-pilot pass, and no build task waits for either signature.*
