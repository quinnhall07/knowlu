# v0.4.7: "Open" on a task (F-22) — design

**Date:** 2026-12-02. **Size: Contract.** It adds a task frontmatter field (a vault byte format) and an allow-list that
decides what the app hands to the browser (roadmap `docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1401-1404`).
No file on the contract list changes (§9). *(Changed 2026-12-02: Quinn approved putting `engine/src/links.rs` and `engine/tests/task_links.rs` on the list, §9 and §12; the CLAUDE.md edit is the main session's, in this lane's PR.)*
**Status:** reviewed twice, and round 2's fixes are applied. Round 1: `docs/reports/2026-12-02-v047-open-on-a-task-spec-review.md`
(§13). Round 2, the last: `docs/reports/2026-12-02-v047-open-on-a-task-spec-rereview.md` (§14).
Next: a plan with a fidelity ledger in `docs/plans/`.
**Governs:** roadmap §5.13 (`:1387-1408`), table row v0.4.7 (`:612`), inventory F-22 (`:1984-1997`).
**Authority:** the cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`) wins over older documents. Nothing
here goes against it. Each decision is checked against `VISION.md` and the two overriding rules at the end of §2.
**Shape:** follows `docs/specs/2026-12-01-sources-in-the-console-design.md` (the v0.4.4 spec, "the sources spec" below).
**Citations** are `path:line` as read in a worktree cut from origin/main `d3374b64` on 2026-12-02. Anything not confirmed in code
is marked *unverified* and listed in §10.

Quinn's steer of 2026-12-02 applies. Nothing here waits on accounts, wording or terms. What this release might make
stale in signed or published text is listed once, in §11.

## 1. What a student gets

- A task from zyBooks, VHL or the school system's calendar feed knows the address of its own page.
- That task's Details has an **Open** button. It opens the page in the student's own browser.
- Lock in opens the page by itself when a task starts: when the student enters Lock in from Home, and again on
  Start next. An Open button also sits beside Done.
- A task with no page shows nothing new: no button, no line, no empty state. Tasks the student makes, and tasks from
  mail, have no page in this release.
- A task whose stored address goes somewhere Knowlu does not open shows one line in Details where the button would
  be. Nothing opens.
- Tasks that already exist get their address on the next slot, because `coursework` and `ingest` run in every slot.
  The student does nothing.

What a student never gets: a click that moves the Knowlu window itself to a web page, or a click that opens a file,
a program or anything that is not an `https` page.

## 2. Decisions

### D1. The field is `link`, one frontmatter line

**Decided.** A task's page address is the frontmatter key `link`. Its value is a JSON-quoted string on one line, made by
`write::to_literal` (`engine/src/write.rs:225-242`: a string that is not ISO-date-like goes through
`serde_json::to_string`). The key is absent when there is no link. A source never writes `link: null` or `link: ""`.
Sync can write `null`: a link deleted by hand on another desktop arrives through `write::to_literal(Null)`
(`write.rs:227`, `sync.rs:2052`, `:2069`), and a student can clear the line to `link: ""`. A `link` of `null` or an
empty string reads as no link everywhere: no button and no line (D9, D10), and it counts as none in D4's comparison.
**Why `link` and not `url`.** `url` already names an event's page inside commitment instance payloads
(`engine/src/eventaccept.rs:123`, `:155`, `:188`), and `ics_url` and `base_url` are config keys (`engine/src/ingest.rs:1203`,
`engine/src/coursework.rs:795`). The roadmap says "link" too (`:1393`).
**Why one line is always safe.** The link rule (D5) admits only printable ASCII from the URL grammar, with no `"` and no
`\`. So the quoted value never needs an escape and never spans lines. `write_literals` refuses a line break anyway
(`write.rs:298-300`).

**Bytes on create.** The source's template gains one line, `link: "<url>"`, as its last frontmatter line, only when the
item has a link. `write::create` then inserts `id:` before the closing `---` (`write.rs:483-496`, by the rule at
`ingest.rs:79`). A VHL task created with a link (template `coursework.rs:184-200`; every value here is made up, and the
host is whichever one this student's dashboard came from, D2):

```
---
title: "LANG 101 — due Mon 09-21 (4 activities)"
course: "lang-101"
domain: school
due: 2026-09-21T23:59
effort_hours: 1.5
effort_confidence: high
effort_source: vendor
importance: 3
importance_reason: "VHL activities due together"
status: active
progress: 0
created_by: vhl
source_uid: "vhl:2000001:2026-09-21"
link: "https://m3a.vhlcentral.com/courses/1000001/sections/2000001/assignments_by_due_date?due_date=2026-09-21"
id: task_0a1b2c3d4e
---
```

An item with no link produces exactly today's bytes. Every template that creates a source's note gains the same
optional line: `coursework.rs:184-200`, `:211-229`, `:235-254`, and `ingest.rs:513-531`, `:544-563`, `:674-693`.

**Bytes on backfill.** An existing note gets the line through `write_literals`, one record first, then the one line,
inserted before the closing `---` (`ingest.rs:79`), so it lands after `id:`. The journal record is
`op: set, field: link, old: null, new: "https://…"`, with the source's actor (D4).

### D2. Which sources write a link

| Source | Where the link comes from | Host |
|---|---|---|
| zyBooks (`coursework`) | Built: `https://learn.zybooks.com/zybook/<code>/chapter/<c>/section/<s>` for the assignment's first section. The payload's `sections[]` carries `chapter_number` and `section_number` (`engine/src/zybooks.rs:269-285`); `<code>` is the book code the fetch already holds (`zybooks.rs:738-745`). With no section listed, the book's page `https://learn.zybooks.com/zybook/<code>`. Both path shapes are *unverified* (§10, U3) | `learn.zybooks.com` |
| VHL (`coursework`) | The bucket's own `detail_url` (`engine/src/vhl.rs:201`), which is a path, joined to the origin of the dashboard link this fetch actually opened. The dashboard host is discovered per enrollment, never built (`vhl.rs:14-16`): the fetch reads `dashboard_link` off the landing page and opens it (`vhl.rs:545-549`, `:616-617`). The only `m3a` in code is one account's captured test constant (`vhl.rs:637`). No link when that origin fails D5 or its host does not match `*.vhlcentral.com` by D6's matcher (a subdomain must end at a dot, so `evilvhlcentral.com` gets none). A host under `vhlcentral.com` that D6's list lacks still gets its link, and Details shows D10's first line, so the miss is visible. The parser already copies the same path into the body (`vhl.rs:278-281`) | the dashboard's own host, under `vhlcentral.com` |
| The school system's feed (`ingest`) | The event's `URL` property, when it has one. A Canvas calendar address for one assignment becomes that assignment's own page on the same host (D2.1). Whether item URLs carry other query parameters, such as a token, is U9 | the feed's own host (D7) |
| Mail | None in this release. No mail claim or card carries a link today (`engine/src/mail/text.rs:73-97`, `:134-146`, `:152-184`) | — |
| The student | None in this release. The console cannot set `link`: it is not in `EDITABLE` (`app/src/commands.rs:149`), which refuses anything else (`:213-233`) | — |
| `judge` | Never. A link is not judgment, and `judge::Item` carries none (`engine/src/judge.rs:48-59`) | — |

A part that would put an unexpected character in a built link gives no link: a zyBooks code outside `[A-Za-z0-9_-]`, a
chapter or section that is not a whole number, a VHL `detail_url` that does not start with exactly one `/`. Every
link, built or read, is written only when it passes D5's form rule. A link that fails is not written and not logged.

**D2.1 Canvas.** A Canvas feed item's `URL` is its calendar page, ending `#assignment_<number>` (an untracked note from the
2026-11-23 Canvas mapping says so; *unverified* here, U2). When the `URL`'s path is `/calendar`, its query has
`include_contexts=course_<digits>` and its fragment is `assignment_<digits>`, the link is
`https://<same host>/courses/<course>/assignments/<assignment>`. Any other `URL` is used as it is. The host never changes.
**Why.** The roadmap's table row says '"Open" takes a task to its page' (`:612`). The calendar view is not the task's page.

### D3. Readers find links in the bytes the device fetched

**Decided.**
- Two new pure functions, `zybooks::links(code, payload)` and `vhl::links(origin, html)`, each answering `(uid, link)`
  pairs. They sit beside `completions` (`zybooks.rs:317-340`, `vhl.rs:294-305`) and spell the uid the same way, so a link
  lands on the note the parser wrote. `parse_assignments` and `parse_dashboard` are not touched: the frozen
  `zybooks-parsed-reference.json` and `vhl-parsed-reference.json` gate them byte for byte (`zybooks.rs:317-320`,
  `vhl.rs:294-296`).
- Both coursework paths collect them: the local fetchers (`coursework.rs:712-805`) and the account path's
  `FetchedSource` bytes (`:912-915`, `:1071-1111`), exactly as `completions_from_sources` does (`:921-940`).
- VHL's origin travels with its bytes. On the local path `login_and_fetch_dashboard` holds the dashboard link it opened
  (`vhl.rs:616-617`) and hands its origin back beside the HTML (`fetch_vhl_into` calls it at `coursework.rs:796`). On the
  account path the origin rides beside `FetchedSource::Vhl`'s `html` (`:914`, filled at `:1097-1098`) and is **not
  posted**: `coursework_request` still sends only `config` and `html` (`:956-958`). A sibling function or a wider return
  is the plan's choice; `coursework-discover`'s caller (`:1661`) has no use for the origin.
- On the account path the server parses the assignments (`:1112-1118`), and **the device never takes a link from the
  server's reply.** A row that carries a `link` key is ignored (`assignment_from_row`, `:888-906`, reads no such key).
- `Assignment` (`coursework.rs:31-50`) does not change: it has 8 struct literals across three files (six in
  `coursework.rs`, one each at `vhl.rs:256` and `zybooks.rs:293`). The links travel as a uid-to-link map into
  `sync_coursework_with_done` (`:337-345`). Whether the map rides a sink beside
  `CompletionSink` (`:919`) or a widened sink is the plan's choice.
- `ingest`'s `Event` (`ingest.rs:40-46`) does not change either. The `URL` property is read from the event's `raw`
  block, which keeps the unfolded lines (`:343-349`, `:357`), with the same `parse_property` (`:314`).

**Why on the device.** A link is the source's fact, and the device already holds the source's bytes. Taking it from the
reply would let a buggy or compromised server write a link through `coursework`. It also needs no cloud change.

### D4. Existing tasks get their link; nothing takes a student's

**Decided.**
- On every run, in the update branch for an active note in `tasks/`, a source link that differs from the note's `link`
  is one more entry in the same `write_literals` call that already carries the title and due date
  (`coursework.rs:465-509`, `ingest.rs:831-867`). Archived and non-active notes are skipped there today
  (`coursework.rs:456-463`, `ingest.rs:820-824`), so they are never backfilled.
- The actor is the source's own: `agent:coursework.<source>` (`coursework.rs:419-426`) and `agent:ingest.blackboard`
  (`ingest.rs:1186-1190`).
- The log line is `updated <stem>: link`, alone or with the other fields. It counts under the existing `updated` key
  (`coursework.rs:2001`). There is no new run-record key: run records are a contract (`:2003-2006`).
- **Judge once holds:** when `journal.human_edited(id, "link")` (`engine/src/journal.rs:416-421`) finds a human record,
  the source leaves the line alone. A hand edit becomes such a record only at the next `rank` (`engine/src/passes.rs:254-259`,
  called at `engine/src/cli.rs:470`), and a slot runs `coursework` and `ingest` before `rank`. So a source also writes
  `link` only when the note's on-disk `link` equals the journal's last known value for `(id, link)`: the `new` of
  `journal::latest_by_field`'s entry (`journal.rs:315-339`), the same fold `detect_external`'s index is built from
  (`passes.rs:71-75`). An absent line, a `link` of `null` or `""` (D1), and no entry all count as none. When the two differ, the edit has not been
  journaled yet: the source leaves the line alone, and `rank` records it as the student's. A link deleted by hand stays
  deleted the same way. No card is filed: `link` is not amendable (`engine/src/approvals.rs:43`), and a link is not worth
  a slot in the day's 15. `ingest`'s title and due date have the same unjournaled-edit gap today (`ingest.rs:831-867`);
  that gap is not this release's.
- **One function decides, for both sources.** T2 writes `links::source_may_set_link(journal, id, on_disk) -> bool` in
  `links.rs`, not in `journal.rs`, which is on the contract list. It covers `human_edited` and the comparison of the disk
  with `latest_by_field`, including how a YAML value on disk compares with the journal's JSON value. `ingest` (T3) and
  `coursework` (T5) both call it and hold no copy of the rule. `coursework`'s update branch always has a journal to pass:
  when its caller passes `None` (`coursework.rs:343`; a test caller does, `:4827`), it opens its own (`:347-351`).
- A source that stops giving a link never removes one.
- A dry run writes nothing and says `would update <stem>: link` (`coursework.rs:495-498`).
- **The first run after the update** writes one `set link` per active task that has a source link, once. Home's What
  changed lists those records that once (`engine/src/surface.rs:2186-2187`, `app/static/js/pages/home_aside.js:89-99`).
  Accepted: there are no users until the pilot, and a vault made after this release gets links at creation.

**Why the same call.** One more field in a write the run already makes. Title and due date take this path today.

### D5. The link rule: one function decides the form

**Decided.** A new engine module, `engine/src/links.rs`, holds the one rule. The readers use it when they write, `surface`
uses it when it reads, and the app's opener uses it before the shell call. A link passes when all of these hold:
- it starts with exactly `https://`, lowercase;
- every character is printable ASCII from this set: letters, digits and `-._~:/?#@!$&'()*+,;=%`. No space, no control
  character, no `"`, `<`, `>`, `\`, `^`, `` ` ``, `{`, `|`, `}`, `[` or `]`, and nothing outside ASCII;
- every `%` starts a `%XX` pair of hex digits;
- the authority (after `https://`, up to the first `/`, `?` or `#`) holds no `@`, so no userinfo;
- the port is absent or `:443`; an empty port (`https://learn.zybooks.com:/x`) is refused;
- the host, lowercased, is two or more labels of `[a-z0-9-]`, each 1 to 63 characters, none starting or ending with `-`,
  with no trailing dot, at most 253 characters, and a last label that is not all digits (so never an IP literal);
- the whole link is under 2048 characters, the cap `external_url_allowed` uses (`app/src/account.rs:2349-2351`).

This is the sources spec's rule for one URL (`docs/specs/2026-12-01-sources-in-the-console-design.md:221-228`, itself
the relay's), narrowed: no brackets, so no IPv6 literal, a strict `%`, and a length cap.
**Why a hand-written rule and not the `url` crate.** The grammar is narrow enough to test case by case, and the engine
does not depend on `url` directly (`engine/Cargo.toml:28-54`; it is in the engine's graph only through `ureq` and
`cookie_store`). A general parser accepts more than this needs, and IDNA in particular.

### D6. The allow-list: the homework sites and the school system

**Decided.** `links::openable(vault, link)` passes a link when D5 passes and its lowercased host matches one of:
- **The homework sites.** The site table's `hosts`. If `engine/src/sites.rs` (sources spec D1, `:61-89`) is on main when
  this build's T2 starts, `links.rs` reads its rows and uses its matcher. If not, `links.rs` holds the same three
  patterns, `*.zybooks.com`, `www.vhlcentral.com` and `m3a.vhlcentral.com` (the relay's rows, as the sources spec
  quotes them, `:82`), with the same grammar: an exact host, or `*.` and a domain of two or more labels, which matches a
  strict subdomain (`:206-210`). T2 checks for `sites.rs` when it starts and again at merge; if the table landed in
  between, T2 folds its list in before merging. v0.4.4's planner is told the same, the other way round (§9). The tests
  stay the same.
- **The school system.** Exactly the host in `state/school-host.json` (D7).
- Nothing else: no host from the vault's config (D7 never takes one from `config/ingest.yaml`), none a student adds, none
  a synced note brings.

**Why not wait for the table.** Three patterns, exactly the relay's two rows. The table can only add to them, so the
small list is safe now and v0.4.7 does not wait on v0.4.4's build.
**Why one list for every source, not one per source.** The check reads the note when the student clicks. It cannot trust
`created_by`, which any writer can set. The list is at most four patterns today.
**Rule 1.** No school's host is written in code. Each vault's school host comes from the feed its account holds (D7).

### D7. The school's host, learned from the feed

**Decided.**
- `ingest` records the host of the feed it read this run in `state/school-host.json`: one JSON object, `{"host": "<host>"}`
  and a newline, through `ledger::dumps_value`. It is written beside the file and renamed over it, as
  `commitments::write_state_file` does (`engine/src/commitments.rs:2230-2238`).
- The host comes from two places only:
  - on the account path, a new `feed_host` field in `/ingest-ics`'s reply: the hostname of the feed URL the server
    already holds (`cloud/supabase/functions/ingest-ics/handler.ts:62`, reply at `:79-82`);
  - the test seam (`ingest.rs:1225-1228`): the host of the URL handed to the test's closure. Production never takes
    it: `ingest::run` passes `None` (`ingest.rs:1106`, called at `engine/src/main.rs:601`).
- On the `ics_url` routes, no account (`:1241-1244`) and the cloud fallback (`:1236-1239`), the file is left as it is.
  **Why.** `config/ingest.yaml` is vault content. A host taken from it would let a program, or a pasted "setup guide",
  widen the list for every task link, synced ones included; and a migrated vault's old `ics_url` on another host would
  flip the school host during any cloud outage, turning every feed task's Open into D10's first line. Every vault has an
  account (there is no free tier), so the account's feed is enough.
  **Accepted:** an account vault whose feed lives only in `config/ingest.yaml`. `/ingest-ics` answers 404 when the account
  holds no feed (`cloud/supabase/functions/ingest-ics/handler.ts:63-65`), `ingest` falls back to the config's `ics_url`
  (`ingest.rs:1236-1239`), and the file is left alone on that route. Such a vault never learns its school's host, and
  every feed task shows D10's sentence 2. No such vault exists before the pilot, and the wizard stores the feed in the
  account (`app/src/scaffold.rs:516`). §11 names it for the pre-pilot pass.
- The host must pass D5's host rule, or the file is not written.
- It is written only after the feed was read. A reply with no `feed_host` (an older server) leaves the file as it is.
  The file is never deleted. A later feed on another host replaces it.
- `state/` is never pushed (`engine/src/sync.rs:1487`). Each desktop learns its own host from its own `ingest`, and nothing
  synced can widen the list.

**Why the server sends the host.** A vault with an account keeps `ics_url: ''` (`app/src/scaffold.rs:516`), because the feed
lives in the account (`ingest.rs:1209-1213`). The device has no other way to know the host. The host is not the secret;
the token in the address is. The address itself still never leaves the server (`handler.ts:3-6`), and that comment gains
one line naming the host as the one part that does.
**Why not the curated campus row's `lms_host`** (`app/src/scaffold.rs:50-75`). Two rows, in the app, which the engine cannot
read. The feed's own host covers every school, curated or not.
**Old and new together.** An old engine reads only `ics` and `past_due_uids` (`engine/src/cloudmodel.rs:1145-1159`) and
ignores `feed_host`. A new engine with an old function gets no host: feed links are written, and Details says it cannot
open them yet (D10). `fetch_ics` keeps its signature, because `engine/tests/cloud_contract.rs:620` and `:639` call it; a
sibling function returns the host. That is the plan's detail.

### D8. The opener: a new app module; `account.rs` does not change

**Decided.** A new module, `app/src/open_link.rs`, with one console command:
- `open_task_link(id: String)`, `#[tauri::command(async)]`, in the console's `generate_handler!` list
  (`app/src/main.rs:270`) and not the wizard's (`:181`).
- It takes a note id, never an address. It asks the engine for the link: `links::task_link(vault, id)` finds the note
  through `ids::build_index` (`engine/src/ids.rs:133`), accepts only a note in `tasks/` or `archive/`, reads its `link`,
  and runs `openable`. The app computes nothing (`app/src/commands.rs:1`).
- Its testable core is `open_task_link_with(cs, id, opener)`, shaped like `open_vault_folder_with`
  (`app/src/open_folder.rs:29-40`). It answers `{ok: true, error: null}` or `{ok: false, error: "<sentence>"}`.
- Its own opener, `shell_open_link(url)`, first calls the engine's `links` form check, the same function `openable` uses
  (the app depends on the engine, `app/Cargo.toml:37`), as `shell_open_folder` checks `existing_folder` first
  (`open_folder.rs:58-59`). One rule in one place: the app holds no copy of it. Then it calls `ShellExecuteW`'s
  `"open"` on a thread of its own in a single-threaded apartment (`:67-83`). On a failure it falls back to `rundll32 url.dll,FileProtocolHandler`, as
  `account::open_in_browser` does (`account.rs:663-668`). The non-Windows stub refuses (`open_folder.rs:86-91`).
- The console lock is released before the shell call.

**Why not reuse `account::open_in_browser`** (`account.rs:646-669`). It admits `http://` and checks nothing more
(`:647`). Its doc lists every caller (`:643-645`), so a new caller would make that contract-list file wrong unless
`contract-engineer` edited it in constraint 4's queue (roadmap `:1402-1403`). `open_folder.rs` made the same choice for
the same reason (`:10-13`). The cost is about fifteen lines of shell call, written twice.
**`open_external` does not change.** It stays on the wizard's list with its Google-only rule (`account.rs:2349-2371`).

### D9. The read model carries only a link that would open

**Decided.**
- `Row` (`engine/src/surface.rs:729-763`) gains `link: Option<String>`, skipped when `None`, as `fit_text` and `fit_why`
  are (`:755-759`). It holds the note's link only when `openable` passes. `row()` reads it from the note's frontmatter,
  which it already holds (`:820`, `meta_text` at `:781-783`).
- `NoteDetail` (`:2253-2263`) gains the same `link`, and `link_refused: Option<String>`, skipped when `None`: the
  sentence Details shows when the note has a `link` that does not pass (D10).
- A `link` of `null` or `""` is no link (D1): `link` and `link_refused` are both absent.
- `surface` reads `state/school-host.json` once per build. It never writes it or anything else.
- The raw frontmatter still reaches the page whole (`:2294`). The page never uses `frontmatter.link` (D10).

**Why the rows carry it.** Lock in builds its queue from the rows (`app/static/js/pages/lockin.js:46-60`), so it needs to
know which task has a page without a second call. The roadmap asks for it (`:1395`).

### D10. Details

**Decided.**
- An **Open** button when `note.link` is present. It calls `KnowluData.call("open_task_link", {id})`. On `{ok: false}` the
  error shows in place.
- When `note.link_refused` is present, that one line shows instead. With neither, nothing shows.
- The engine's three sentences, which `console-ui` may tighten:
  1. another host: "Knowlu doesn't open this link. It goes to `<host>`, which isn't one of your sites."
  2. a feed link before the school's host is known: "Knowlu can't open this link yet. It doesn't know your school's site."
  3. a link that fails the form: "Knowlu doesn't open this link. It isn't a secure web address."
- Which one: a link that fails D5 gets sentence 3. A link that passes D5 but not D6 gets sentence 2 only when no school host
  can be read (no file, a file that does not parse, or a host that fails D5) and the note's `created_by` is the feed's, `blackboard` (`ingest.rs:525`, `:557`, `:687`);
  otherwise sentence 1. `created_by` picks the words only, never the outcome: D6 decides whether a link opens.
- **No page ever puts a link in an `href`, a `src`, `window.open` or `location`.** The main window has no navigation
  filter (the app's one `on_navigation` filter is on the mail sign-in popup, `app/src/mail.rs:596`; the mail window
  itself has none, `:479`), and the CSP's
  `default-src 'self'` (`app/tauri.conf.json:10`) does not stop a top-level navigation. An external `href` would carry
  the Knowlu window itself away.

### D11. Lock in

**Decided.**
- An **Open** button beside Done (`lockin.js:131-140`) when the current row has `link`.
- The page opens by itself **once per task start**: on a mount reached from inside the app (Home's Lock in link,
  `app/static/js/pages/home.js:153`) for the first task, and on Start next (`lockin.js:262-271`) for each next one.
- It never opens by itself when Lock in is the app's first page (start-up or a reload at `#lockin/<id>`; the router
  mounts the address it starts on, `app/static/js/router.js:86-90`), from `update` (`lockin.js:322-328`), on Undo, on a
  break or on Hide time.
- A refusal or failure shows the kit's toast once. The session goes on.

**Why it opens by itself.** The roadmap says Lock in opens the page when the task starts (`:1399`). **Why not on a
reload.** An app restored on a Lock in address would open a browser nobody asked for.

### D12. Left out of this release

- **A link the student types.** Most hand-made tasks are not on a site, and the allow-list would refuse most links a
  student pastes.
- **Links from mail.** No mail claim carries one (D2). A test makes the first mail writer that adds one fail by name (§7),
  so it comes through review. Any later mail link passes the same open-time check.
- **A fallback to the school system's front page** when a feed item has no `URL`. Quinn's call (§12, Q2). *(Changed 2026-12-02: answered, no Open; §12.)*
- **Open on every row of Home and Tasks.** Quinn's call (§12, Q1). *(Changed 2026-12-02: answered, Details and Lock in only; §12.)*
- **A navigation filter on the main window.** It would back up D10's rule, but it touches every page's navigation. A
  separate change, later.

### The two overriding rules, `VISION.md` and the cloud design

- **No single-user assumption.** No school's host is in code: each vault's comes from its account's feed (D7), never from
  the vault's config. The homework hosts are the vendors', from the site table, and VHL's link is built on the host this
  student's own dashboard came from (D2). Nothing names a vault, machine or account.
- **No frozen reference regenerated.** No fixture note carries `link:` and no new fixture file is added (§5, §6).
- **"Failures are visible; silence is never ambiguous"** (`VISION.md:183`): a refused link says so in Details; a refused
  open says why.
- **"Every automation is editable text"** (`VISION.md:184`): the link is one plain line in the note.
- **An authoritative source changed applies** (`VISION.md:46`): the link is the source's, written like its title and due
  date, and it never overrides what the student set (D4).
- **Fetch on device, think in the cloud.** Links come from the bytes the device fetched (D3). The feed's address stays
  on the server; only its host comes down (D7). A link never goes to a model.

## 3. Security review: every way a hostile link could reach the opener

**What the opener guards.** `ShellExecuteW`'s `"open"` runs whatever handler Windows has for the string: a file, a
program, `file:`, `ms-settings:`, `search-ms:` and the like. So the opener must hand it only an `https` page on a host
Knowlu chose. Three checks stand between a note and the shell, and each runs on every click:
1. **The page cannot supply an address.** The command takes an id; the link is read from the note on disk at the click
   (D8). The page cannot write one either: `link` is not in `EDITABLE` (`app/src/commands.rs:149`, `:213-233`).
2. **`links::openable`** (D5, D6), in the engine, before the app sees the link.
3. **The opener's own guard** runs D5 again just before the shell call (D8), so the shell function on its own opens
   nothing but an `https` address of the right form.

| # | Route | How a hostile link arrives | What stops it |
|---|---|---|---|
| 1 | A local writer | The student, or a program on the machine, writes `link: "…"` into a task, edits `config/ingest.yaml`, or writes `state/school-host.json` | The open-time check (2, 3). D7 never reads `config/ingest.yaml` for the host. A program that can write the vault folder can already do anything the student can, so all three are outside this design |
| 2 | Another desktop, through sync | A whole note (`/sync-pull`) or a foreign `set link` record, applied field by field under sync's actor (`engine/src/sync.rs:2038-2072`); `link` is not amendable, so a conflict is "later write wins", named (`:2043-2046`) | The open-time check on this device. The school host lives in `state/`, which never syncs (`sync.rs:1487`), so no synced record can widen the list |
| 3 | A compromised server, through sync rows | As 2 | As 2 |
| 4 | The server's coursework reply | A `link` key in a reply row | Never read (D3). Links come only from the vendor bytes the device fetched |
| 5 | The server's `/ingest-ics` reply | A hostile feed text, or a `feed_host` naming the attacker's host | **Residual.** A compromised server can name a host and serve a feed linking to it. Bounds: `https` only, a DNS name only, and a click is still needed (Open, Lock in or Start next). The same server already serves the feed and every synced note; a page in the student's browser is what any link in an email is |
| 6 | The feed itself | A school system item linking elsewhere, or a feed the student pasted that is not the school's (route F takes "any link the student pastes", roadmap `:911`) | Only the feed's own host opens (D7). A pasted feed's links open only on that feed's host, which the student chose |
| 7 | Vendor content (zyBooks, VHL) | A crafted `detail_url`, book code or section number, or a landing page naming another dashboard host | zyBooks links are built on a fixed origin; VHL's on the dashboard origin the fetch opened, only when it passes D5 and is `vhlcentral.com` or under it (D2). Only a VHL path starting with exactly one `/`, a code of `[A-Za-z0-9_-]` and whole numbers are used (D2); then D5, and D6 at open |
| 8 | Mail | A claim or card carrying a link | None does today (`engine/src/mail/text.rs:73-184`). A tripwire test fails when one starts (§7). A later one meets the same open-time check, and mail can never add a host |
| 9 | An approved `kind: task` card | `materialize` copies the card's fenced payload whole into a new note (`engine/src/approvals.rs:2102-2134`), so a payload's `link:` would land | The open-time check |
| 10 | The page (script injection, a tampered page) | A call with a forged argument | The command's only argument is an id, looked up by exact key (`ids::build_index`, `engine/src/ids.rs:133`); a non-task note is refused (D8). Nothing on the page navigates to a link (D10) |
| 11 | Look-alike addresses | `https://learn.zybooks.com@evil.example/`, `https://evil.example\@learn.zybooks.com/`, `https://learn.zybooks.com.evil.example/`, `https://evilzybooks.com/`, `https://1.2.3.4/`, `https://[::1]/`, `https://zybooks.com:8443/`, a non-ASCII host, a percent-encoded host, a trailing dot, `HTTPS://`, `http://`, CR or LF, 2048 characters or more | Each is refused by D5 or D6; §7 lists each as a test case |
| 12 | Non-web schemes | `file:`, `javascript:`, `ms-*:`, `search-ms:`, a bare path | `https://` must be the exact prefix, checked at 2 and 3 |
| 13 | Content on an allowed host | A Canvas page, an open redirect, a page a classmate can post | **Residual.** It is a page in the student's browser, the same as following it from the site |

**Lock in raises the stakes a little.** It opens without a press of Open. It still opens only behind the student's own
press (Lock in on Home, or Start next), never on start-up, a reload or a poll (D11), and through the same three checks.
**What `reviewer` should read first:** D5's character set and host rule, D6's matcher against the relay's cases,
`open_link.rs`'s guard order, and the static test that no page builds an `href` from a link.

## 4. What each command reads, writes and exits with

| Command | Reads, new | Writes, new | Exit |
|---|---|---|---|
| `coursework` | The links in the vendor bytes it already fetches (D3) | `link` on create, and one `set link` per active task whose source link differs, as `agent:coursework.<source>`, through `write` (D1, D4). `--dry-run`: nothing | Unchanged: always 0 |
| `ingest` | Each event's `URL` property; `feed_host` in `/ingest-ics`'s reply | `link` on create and backfill, as `agent:ingest.blackboard` (D4); `state/school-host.json` (D7). A failed write of that file is one line, `ingest: school host not recorded (<error>)`, and changes nothing else | Unchanged: 0, or 1 when no feed could be read (`ingest.rs:1197-1248`) |
| `surface` | `link` in each note; `state/school-host.json` | Nothing | Unchanged |
| `rank` | Nothing new. A hand edit to `link` becomes the student's record through `detect_external`, as for any field (`passes.rs:254-259`) | Unchanged | Unchanged |
| `sync` | Nothing new: `link` travels as any field does | Unchanged | Unchanged: always 0 |
| `judge` | Nothing new. A link never reaches a model (`judge.rs:48-59`) | Unchanged | Unchanged: always 0 |
| `write` | — | `write set` takes any field, `link` included (`engine/src/main.rs:689-700`). The open-time check treats the result like a hand edit | Unchanged |
| `coursework-discover` | Nothing new | Nothing (it never writes) | Unchanged |
| App: `open_task_link(id)`, new | The note's `link` and `state/school-host.json`, through the engine | Nothing. No note, no app data, no log line with the address | Answers `{ok, error}`; never throws to the page |

**Lines the engine prints.** Field names only, never a link's value: `updated <stem>: link`, `would update <stem>: link`.
Issue reports already replace any address in a log with `<url>` (`app/src/report.rs:48-53`, `:113`); this keeps a link
out of the logs in the first place.
**The gate.** `coursework` and `ingest` stay behind the 72-hour entitlement gate (`engine/src/entitle.rs`); a gated run
writes no link. `surface` and the opener are never gated, so a task that has a link opens without an entitlement.

## 5. The read model and the three references

| Where | Gains | When it is absent |
|---|---|---|
| `Row` (every row in `must_do`, the ranked list and `recommended`) | `link`: the address, only when it would open | No `link:` in the note, or a refused one |
| `NoteDetail` | `link`, as above | As above |
| `NoteDetail` | `link_refused`: one sentence (D10) | No `link:`, or one that opens |

**The three references stay byte-identical.** `surface-today-{s1,s1-migrated,full}.json` are built from three fixture vaults
at a pinned day (`engine/tests/surface_oracle.rs:16-40`). No fixture note carries `link:` (a search of
`engine/tests/fixtures/` for `link:` finds none), so no row gains the key, and a skipped `None` prints nothing. No
reference is regenerated, and §7 runs the three existing tests unchanged. `NoteDetail` is not in any reference.
**The eight Python-written references are untouched.** The frozen parsers do not change (D3), and the feed fixture
`engine/tests/fixtures/blackboard.ics:26-69` has no `URL` property, so the notes `ingest` makes from it are unchanged.
**Documents that follow.** `docs/surface/anatomy.md` (the `Row` fields), `docs/reference/engine-commands.md` (`coursework`
at `:37-57`, `ingest` at `:85-101`) and `docs/reference/app.md` (the command and its list) gain the new parts (T10).

## 6. What must not break

1. **Frozen references.** The eight Python-written references and the three `surface-today-*.json` are not regenerated
   and still pass. No file is added under `engine/tests/fixtures/` (that folder is on the contract list); tests build
   their feeds and payloads inline.
2. **Notes with no link are byte-identical** to today's, on create and on every later run.
3. **One line through `write`.** Every link write is `write::create` or `write_literals`: the journal record first, the one
   line second. No note is parsed and re-dumped.
4. **Judge once.** No agent re-sets a `link` the journal shows a human set, or one edited by hand that `rank` has not
   journaled yet (D4). No card is filed for a link, and the day's cap of 15 is untouched.
5. **`surface` never writes**, `state/school-host.json` included.
6. **Exit codes.** `coursework`, `judge` and `sync` always exit 0. `ingest`'s codes do not change; a school-host file it
   cannot write is a line, not an exit.
7. **The frozen parsers** `zybooks::parse_assignments` and `vhl::parse_dashboard` are not touched, and `Assignment` and
   `Event` keep their fields (D3).
8. **The feed's address never leaves the server.** Only its host does (D7). No log line on either side carries an address
   or a link.
9. **The opener** opens only what passes D5 and D6, takes an id and never an address, and is on the console list only.
   `account.rs` does not change, and `open_external` stays on the wizard list with its rule.
10. **No page navigates to a link**, by `href`, `src`, `window.open` or `location` (D10).
11. **`state/` stays device-local.** The school host never syncs; nothing synced widens the list.
12. **Lock in never opens a page by itself on start-up, a reload or a poll** (D11).
13. **Coursework needs no cloud change.** Links never come from the server's reply (D3).
14. **The gates:** 0 warnings (the one accepted `.rsrc` line aside), `cargo test --workspace` green, tests never leave the
    machine (a server in a test binds `127.0.0.1:0`), `tauri` never enters the engine.

## 7. Tests

Written first (T1; the opener's by T7, §9), failing, then made to pass. A new integration file is named for its piece;
unit tests sit in the module they test.

**The link rule and the allow-list** (`engine/tests/task_links.rs`, new; D5, D6):
- Opens: `https://learn.zybooks.com/zybook/X/chapter/1/section/2`; a VHL `m3a` address with a query; `:443`; an uppercase
  host (matched lowercased); the school host from the state file.
- Refused, each by its own case: every address in §3 rows 11 and 12; `https://` alone; an empty host; an empty port
  (`https://learn.zybooks.com:/x`); a one-label host;
  a label of 64 characters; a label starting with `-`; `%` not followed by two hex digits; every excluded character in
  D5, one case each; a host on neither list.
- The matcher, with the relay's cases (sources spec `:206-210`): `*.zybooks.com` matches `zyserver.zybooks.com` and
  `learn.zybooks.com`, and refuses `zybooks.com.evil.example`, `evilzybooks.com` and `notzybooks.com`. The homework
  patterns are exactly the three in D6 (or, once `sites.rs` exists, exactly its rows' `hosts`).
- The school host: with no state file, a link on a `created_by: blackboard` note is refused with sentence 2 ("doesn't
  know your school's site"), and the same link on a `created_by: zybooks` note with sentence 1; with a malformed file,
  the same, and no panic; with a file, an exact match opens and a sibling subdomain does not, whatever `created_by` says.
- `task_link`: an unknown id, a note with no `link`, a note with `link: null`, a note with `link: ""`, a note in
  `approvals/`, and a refused link each give their named refusal, the `null` and `""` notes the same as no `link` (D1);
  a task in `tasks/` or `archive/` with a good link gives the link.
- `source_may_set_link` (D4), each case once: no line on disk and no journal entry; `link: null` on disk; the disk equal
  to the journal's last value; the disk differing from it; a human record on `link`. The source cases below show each
  source calls it.

**`coursework`** (unit tests in `coursework.rs`, `zybooks.rs`, `vhl.rs`; D2-D4):
- `zybooks::links`: the first section's address; the book's page when there is no section; no link for a code with a
  character outside `[A-Za-z0-9_-]` or a section number that is not whole. The frozen
  `the_parsed_payload_matches_python_byte_for_byte` (`zybooks.rs:908-939`) passes untouched.
- `vhl::links`: a path joins to the origin it is given, `m3a` or another host under `vhlcentral.com`; an origin off
  `vhlcentral.com`, or one failing D5, gives no link, the origins `https://evilvhlcentral.com` and
  `https://vhlcentral.com.evil.example` included; `//evil.example/x`, `https://evil.example/x` and a path with a space
  give no link. The local fetch hands back the origin of the dashboard link it opened (an injected opener, as the
  existing `login_and_fetch_dashboard` tests use). On the account path the posted request is byte-identical with and
  without the origin. The frozen VHL parse test passes untouched.
- Create: the note's frontmatter ends `link: "…"` then `id:`, the exact bytes of D1; an item with no link gives today's
  exact bytes.
- Backfill: an active note gains one record (`set`, `link`, `old: null`, the source's actor) and one line, and nothing else
  in the file changes; a second run writes nothing; the run's `updated` count includes it.
- A human record on `link` leaves the line alone and files no card; an archived note and a done note are not touched; a
  source that stops giving a link leaves it in place; `--dry-run` writes nothing and prints `would update <stem>: link`.
- A hand-edited link with no journal record yet survives a `coursework` run and an `ingest` run, and the next `rank`
  records it as the student's; a link deleted by hand is not put back.
- The account path, with a `127.0.0.1:0` server answering `/ingest-coursework`: the link comes from the posted bytes, and a
  reply row carrying `"link": "https://evil.example/"` writes nothing of it.

**`ingest`** (unit tests in `ingest.rs`; D2, D4, D7):
- A feed built inline with `URL;VALUE=URI:https://<feed host>/…` creates a note whose frontmatter ends with that link
  then `id:`. The existing feed fixture creates today's bytes.
- The Canvas rewrite (D2.1): a calendar address with `include_contexts=course_12` and `#assignment_34` becomes
  `https://<same host>/courses/12/assignments/34`; one with no fragment stays as it is.
- Backfill and the human rule, as for `coursework`, with actor `agent:ingest.blackboard`.
- `state/school-host.json`: written as `{"host": "<host>"}` and a newline from the reply's `feed_host` (a `127.0.0.1:0`
  server) and from the test seam's URL; not written when the reply has none, when the host fails D5, when the fetch
  failed, or when the feed came by an `ics_url` route (no account, the cloud fallback); an existing file is left alone in
  each of those cases. Which host to record is a pure function of how the feed was read, so each route is tested
  without a credential or a network.

**`surface`** (unit tests in `surface.rs`; D9):
- `Row.link` present for a link that opens; absent for none and for a refused one. `NoteDetail.link` and
  `link_refused` likewise, with the right sentence for each refusal. A note with `link: null` and one with `link: ""`
  each give no `Row.link`, no `NoteDetail.link` and no `link_refused` (D1).
- `surface` writes nothing when the state file is present, absent or malformed (`surface::tests` already proves it never
  writes; the case gains the file).
- The three `surface_today_*_is_frozen` tests (`engine/tests/surface_oracle.rs:38-40`) pass with no file regenerated.

**`/ingest-ics`** (`cloud/supabase/functions/ingest-ics/handler_test.ts`; D7): the reply carries `feed_host`, the stored
URL's hostname; it carries no path, query or token; a 404 and a 502 still carry neither.

**Mail tripwire** (a unit test beside `engine/src/mail/text.rs`; D12): each writer's output for a claim fixture has no
`link:` line. Its message names this spec's §3 row 8.

**The opener** (`app/tests/open_link.rs`, new, written first by T7; D8):
- An openable link reaches a recording opener once, exactly as stored, and the answer is `{ok: true, error: null}`.
- A link on another host, every §3 row 11 and 12 case, no link, an unknown id and an `approvals/` id each answer
  `{ok: false}` with the named sentence, and the recorder is never called.
- `shell_open_link` called directly with `file:///C:/Windows/notepad.exe` and with `http://example.com/` returns `Err`
  before the shell call.
- The command's signature takes the managed state and `id: String` and nothing else (as `app/tests/open_folder.rs:184-186`
  pins `open_vault_folder`'s).
- `app/tests/handler_lists.rs`: the console list names `open_link::open_task_link` and the wizard list does not, as it does
  for `open_vault_folder` (`:132-139`). `app/tests/ui_shell.rs:300`'s count rises by one, recounted when the task runs.

**The pages** (static tests in `app/tests/`; D10, D11):
- No file under `app/static/js/` reads `.link` into an `href`, `src`, `window.open` or `location`. A task's `.link` is
  read only as a true-or-false check that shows a button or starts `KnowluData.call("open_task_link", {id})`, and is
  never passed to an `href`, a `src`, `window.open`, `location` or click-through text. The second check skips `wizard.js`, whose `.link` is the
  feed-connect reply, never a task's, and never reaches an `href` (`wizard.js:752-755`, `:783`, `:813`).
- Details shows Open only behind `note.link` and the line only behind `note.link_refused`.
- Lock in's automatic open is called from the in-app mount and from `next()` only: never from `update`, `undo` or the
  break and hide handlers, and never when the router's first route is Lock in.

## 8. The live proof

Run by the main session, on staging, in a scratch profile on a scratch vault, through the DOM. No subagent holds a
session. Screenshots by window handle only. The roadmap's three checks (`:1405-1406`), and two more:
1. After one slot, a zyBooks task and a VHL task each show Open in Details. Open brings up the browser on the task's page:
   `learn.zybooks.com` on the first section, and VHL's page for that due date.
2. A task's `link` hand-edited in the scratch vault to `https://example.com/` shows the refused line in Details, and a
   slot run between the edit and the look leaves the edit in place (D4). A direct `open_task_link` call through the DOM
   answers `{ok: false}`, and no browser window appears.
3. Lock in from Home opens the first task's page. Start next opens the next one's. A reload at `#lockin/<id>` opens
   nothing.
4. With staging's `/ingest-ics` deployed (T4), a feed task with a `URL` opens on the school's host, and
   `state/school-host.json` holds that host. Before the deploy, the same task shows "doesn't know your school's site".
5. The scratch vault's journal holds one `set link` per backfilled task, each under the source's actor, and a second
   slot adds none.

The PR says what was run and what was seen. The scratch profile is removed afterwards.

## 9. Tasks

Before any task: `reviewer` (Opus 5.5, high) reviews this spec, with the security read, into `docs/reports/`; then
`planner` (Opus 5.5, xhigh) writes the plan with its fidelity ledger. Every dispatch passes its model and effort by
hand. Each implementer writes its module's unit tests from §7 first, then the code. `contract-reviewer` (Opus 5.5,
xhigh) reads the diffs marked CR: T6, because it edits `surface.rs` and the oracle freezes its output, the rule v0.4.3
applies to every `surface.rs` diff (`docs/specs/2026-12-01-v043-shown-design.md:340-341`).

| Task | Agent (model, effort) | Files | What, and why this agent |
|---|---|---|---|
| **T0** shapes | main session | none in the repo | On a scratch profile with the dev logins: does a zyBooks section open at D2's path; does VHL's `detail_url` page open in a signed-in browser; does a live Blackboard feed and a live Canvas feed carry a `URL` property, and of what shape (D2.1); does VHL's dashboard host vary (U4); do item URLs carry other query parameters (U9). The plan records shapes only, never a value. A live read is the main session's |
| **T1** failing tests | `test-writer` (Opus 5.5, high) | new `engine/tests/task_links.rs`; `app/tests/ui_details.rs`, `ui_lockin.rs`, `ui_cross.rs`; a test in `engine/src/mail/text.rs` | §7's link-rule, page and mail-tripwire tests, failing. Tests only, from the spec. The opener's tests are T7's, so the workspace compiles from T2 on. *(Changed 2026-12-02: the CLAUDE.md edit that puts `engine/src/links.rs` and `engine/tests/task_links.rs` on the contract list is the lane's first commit, made by the main session before T1 starts. So `engine/tests/task_links.rs` is `contract-engineer`'s (Opus 5.5, xhigh), reviewed by `contract-reviewer`; the other test files and the mail test stay `test-writer`'s.)* |
| **T2** the rule | `implementer` (Opus 5.5, high) | new `engine/src/links.rs`; `engine/src/lib.rs` (one `mod` line) | D5, D6, `task_link`, `source_may_set_link` (D4), the three sentences and the rule that picks one (D10). High, not the implementer's default medium (`CLAUDE.md:131`), by the map's first question (`CLAUDE.md:142-143`, a silent error that could leak a credential): a crafted string that reaches `ShellExecuteW` can start a program as the student, and that program can read their Credential Manager entries. Medium is the alternative. Checks for `sites.rs` at start and at merge (D6). If Quinn puts it on the contract list first, this is `contract-engineer`'s (Opus 5.5, xhigh). *(Changed 2026-12-02: Quinn approved the list edit, and it is the lane's first commit, before T1. So T2 is `contract-engineer`'s (Opus 5.5, xhigh), and `contract-reviewer` reads its diff.)* |
| **T3** the feed | `implementer` (Opus 5.5, medium) | `engine/src/ingest.rs`; `engine/src/cloudmodel.rs` | D2's feed row, D2.1, D4 for `ingest` through T2's `source_may_set_link`, D7's file. Specified, checked by tests |
| **T4** the host | `cloud-engineer` (Opus 5.5, high) | `cloud/supabase/functions/ingest-ics/handler.ts`, `handler_test.ts` | `feed_host` in the reply (about three lines) and the comment's one line (D7). Staging deploy: the main session. **Production deploy: waits for Quinn's word** |
| **T5** the vendors | `implementer` (Opus 5.5, medium) | `engine/src/zybooks.rs`; `engine/src/vhl.rs`; `engine/src/coursework.rs` | D2's vendor rows, D3 (VHL's origin included), D4 for `coursework` through T2's `source_may_set_link`. The frozen parsers stay untouched |
| **T6** the read model | `implementer` (Opus 5.5, medium), CR | `engine/src/surface.rs` | D9. The three references must pass unchanged |
| **T7** the opener | `implementer` (Opus 5.5, high) | new `app/tests/open_link.rs`, written first; new `app/src/open_link.rs`; `app/src/lib.rs`; `app/src/main.rs` (one name in the console list); `app/tests/handler_lists.rs`; `app/tests/ui_shell.rs` (the count) | §7's opener tests, then D8. High for T2's reason: this is the shell call itself. Recounts both lists before quoting a number |
| **T8** the pages | `console-ui` (Opus 5.5, high) | `app/static/js/carried/details.js`; `app/static/js/pages/lockin.js`; their CSS; `app/static/js/router.js` only if D11's first-route rule needs a flag from it | D10, D11. Pages are `console-ui`'s |
| **T9** review | `reviewer` (Opus 5.5, high) | `docs/reports/` | Every diff not marked CR, and the security read §3 names. Everything T1-T8 changed passes through it or `contract-reviewer` before a push |
| **T10** documents | `docs-keeper` (Sonnet 5.5, high) | `docs/reference/engine-commands.md`, `docs/reference/app.md`, `docs/surface/anatomy.md`; `HANDOFF.md` at the milestone | §5's documents |
| merge | `integrator` (Opus 5.5, high) | — | The merge train, if the tasks run in separate worktrees |
| proof | main session | — | §8, on staging |

**Waves.**

| Wave | Tasks | Why this order |
|---|---|---|
| 0 | T0, T1 | T0 fixes D2's shapes before T3 and T5 build them; tests come first |
| 1 | T2, T4 | Every engine and app task calls `links`; T4 touches nothing else |
| 2 | T3, T5, T6, T7 | Disjoint files, all on T2 |
| 3 | T8 | Needs T6's fields and T7's command |
| 4 | T9, then T10, then the proof | Review before documents; the proof last |

**The gate in each wave.** `app/tests/open_link.rs` lands with T7, so the workspace's tests compile once T2 is in. T1's
page tests stay red until T8 by design. So until T8 a task's gate is `cargo build --workspace` at 0 warnings and
`cargo test` on the targets it names (for T2, `cargo test -p knowlu-engine --test task_links`; for the others, their
modules' unit tests). From T8 on, and at T9, the gate is the full `cargo test --workspace`.

**How the lane merges.** The lane runs on one branch, and the tasks' worktrees merge into it (the integrator's train).
It merges to main as one PR after T9, with `cargo test --workspace` green, so T1's red tests never sit in a PR that CI
gates (`ci.yml` runs the full workspace on every PR); T10 and the §8 proof come before that PR is called ready (wave 4).
The PR merges on green CI and a passing review and waits for no tag (below).

**Files that force an order with other releases.** What is in flight now (HANDOFF §1 on `docs/handoff-build-first`,
`4b9a6a62`): v0.4.3 on two branches, `feat/v043-read-model` and `feat/v043-records-settings`, and the v0.4.4 plan, being
written and not yet on main.
- `engine/src/coursework.rs` is v0.4.4's too (its T3: the VHL base check). `ingest.rs` and `surface.rs` are touched by most
  releases; `surface.rs` is being edited now on `feat/v043-read-model`. Whichever lands second rebases. This release only
  adds to them; it rewrites no function another release changes.
- `engine/src/sites.rs`: if v0.4.4's T2 is on main before this T2 starts, `links.rs` reads it. T2 checks again at merge
  and folds its list in if the table landed meanwhile (D6). The controller gives v0.4.4's planner one line: "if
  `links.rs` exists, fold its list into `sites.rs`".
- `app/src/main.rs`'s console list and `app/tests/ui_shell.rs:300`'s count: v0.4.3's T12, on
  `feat/v043-records-settings`, adds five names at `main.rs:270` and moves the count from 73 to 78
  (`docs/specs/2026-12-01-v043-shown-design.md:356`), and every release that adds a command moves it again. T7 recounts at
  merge.

**Waiting for Quinn's word.**
- The production deploy of `/ingest-ics` (T4). Until it ships, production vaults with an account write feed links that do
  not open yet (D7). It belongs before the v0.4.7 tag.
- The v0.4.7 tag. Finished work does not wait for any tag: it merges to main on green CI and a passing review, and every
  tag is still asked of Quinn. PR #125 (merged) records this in HANDOFF §1 and in the roadmap's dated markers.
  Asked of Quinn: does finished work wait for a v0.4.2 release?
  Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"
- Whether any build waits for Draft A or Draft C to be signed is with Quinn, asked 2026-12-02 and unanswered. Roadmap
  §5.13 (`:1387-1408`) names neither draft, and nothing in this spec rests on either as far as this read found; this
  spec decides nothing about it, and the start of T0-T8 follows Quinn's answer.
  - **Changed 2026-12-02: answered.** Asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in): Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." So the start of T0-T8 waits for no signature. This spec still decides nothing about the drafts.
- A rule change, recommended: put `engine/src/links.rs` and `engine/tests/task_links.rs` on the contract list, as the
  sources spec did for its two files (`:1555`). It is not needed to start.
  - **Changed 2026-12-02: approved.** Quinn approved "Contract list gains links.rs" (v0.4.7: `engine/src/links.rs` and `engine/tests/task_links.rs` join the contract list), one of three small CLAUDE.md edits, all approved. The main session makes the edit in this lane's PR, as the lane's first commit, before T1 starts; it is not made yet. T1's `task_links.rs` and T2 are then `contract-engineer`'s, and `contract-reviewer` reads both diffs (their rows above).

## 10. Unverified, and the check that settles each

| # | Not confirmed | Why it matters | The check |
|---|---|---|---|
| U1 | Whether a live Blackboard feed carries a `URL` property. The fixture has none (`engine/tests/fixtures/blackboard.ics:26-69`) | Without one, Blackboard feed tasks get no Open (Q2) | T0 reads a live feed's property names |
| U2 | Canvas's `URL` shape: the calendar page with `include_contexts=course_<n>` and `#assignment_<n>`. Only an untracked note says so, and nothing in this worktree | D2.1's rewrite matches only that shape; any other passes through unchanged, on the same host | T0 on a live Canvas feed; if the shape differs, the plan drops D2.1 and keeps the `URL` as given |
| U3 | zyBooks' section path `/zybook/<code>/chapter/<c>/section/<s>` and book path `/zybook/<code>` on `learn.zybooks.com`. Nothing in code names either; `learn.zybooks.com` appears only as a header (sources spec `:82`) | A wrong path opens a zyBooks error page | T0, signed in. If the section path is wrong, the book page is used; both stay on `*.zybooks.com`, so D6 does not change |
| U4 | That VHL's `detail_url` page opens in a signed-in browser on the dashboard's host, and whether that host varies by enrollment or account. Code names `m3a` only in one capture's test constant (`vhl.rs:637`) | A wrong path opens a VHL error page; a host D6's list lacks gets D10's first line | T0, signed in. It records the path's result and whether the dashboard host varies, as a shape only, never a value. If the host varies, `links.rs` uses `*.vhlcentral.com` for opening only: that pattern opens a browser and sends no password, so the password hosts stay as they are, and the plan tells v0.4.4 |
| U5 | That every school's feed items link to the feed's own host, not a sibling (a Canvas school with its own domain, say) | A sibling host is refused, with D10's line | T0 on the feeds at hand; the line makes a miss visible, not silent |
| U6 | Whether `engine/src/sites.rs` is on main when T2 starts, or lands before T2 merges | Which branch of D6 T2 builds, and whether it folds at merge | T2 looks at start and again at merge |
| U7 | That `ShellExecuteW` hands a long address with a query and a fragment to the browser whole | A cut address opens the wrong page | §8 step 1 uses VHL's address, which has a query |
| U8 | The Deno URL parser lowercases the hostname T4 sends | D7 compares lowercased hosts; the engine lowercases anyway | T4's test |
| U9 | Whether feed item URLs carry query parameters other than D2.1's, such as a token or session value. The feed's own address is a capability (`ingest-ics/handler.ts:3-6`) | A link is synced, journaled and printed whole in Home's What changed (`surface.rs:2186-2187`), so a token would sit in plain text in each of them | T0 records which parameter names appear, never a value. If any carry more than D2.1's, the plan drops the query from feed links before D5 |

## 11. Before the pilot

No signed or published sentence is made wrong by this release, as far as this read found. Two to re-read in the
pre-pilot pass, and nothing to edit now:
- `site/privacy.html:80` says the account holds "the text of every task and note". That now includes each task's page
  address. The sentence stays true; the pass may want to say so.
- `site/privacy.html:82` says the feed's link is stored encrypted and never logged. The feed's host now comes back to the
  device in a reply (D7). Not a log, so still true.

One more for the same pass, a product sentence and not a published one: D10's sentence 2 says "can't open this link
yet". A vault whose feed lives only in `config/ingest.yaml` never learns its school's host (D7, accepted), so for it
"yet" never ends. The pass may drop the word "yet".

## 12. Questions that are Quinn's

1. **Where does Open show?** Recommend: in a task's Details and in Lock in only. Home stays as quiet as it is, and every
   row already carries `link`, so adding Open to Home's and Tasks' rows later is a page-only change.

   Quinn, 2026-12-02: "Details and Lock in only (Recommended)"
2. **A school-system task with no page of its own: no Open, or Open to the school system's front page?** Recommend: no
   Open. A front page is not the task's page. If live Blackboard feeds carry no `URL` (U1), Blackboard tasks get Open when
   a Blackboard reader writes real links.

   Quinn, 2026-12-02: "No Open (Recommended)"

Decided here without asking, each low-stakes and reversible: the name `link` (D1); Canvas's calendar address becomes the
assignment's page (D2.1); no card for a link and no new run-record key (D4); the one-time What changed burst after the
update (D4); the engine's three sentences, which `console-ui` may tighten (D10); Lock in also opens on Start next (D11);
done and archived tasks open too (D8).

## 13. What round 1 changed

Review: `docs/reports/2026-12-02-v047-open-on-a-task-spec-review.md` (PASS WITH FIXES), plus a fact-check of the cites.
- **I1** (judge once): D4 now writes `link` only when the on-disk value equals the journal's last value
  (`journal::latest_by_field`); an unjournaled hand edit survives; §6 item 4, a §7 case and §8 step 2 follow; ingest's
  title and due gap is named as not this release's.
- **I2** (vault widens the list): D7 takes the host only from `feed_host` and the test seam and leaves the file alone on
  the `ics_url` routes; D6, rule 1, the overriding-rules bullet, §3 row 1 and the §7 ingest case follow.
- **I3** (VHL host): the link joins `detail_url` to the dashboard origin the fetch opened, carried beside the HTML and not
  posted (D2, D3, D1's note, §3 row 7, §7, U4, T0). Decided here: a host under `vhlcentral.com` that D6 lacks still gets
  its link, so D10's line makes the miss visible; I read the review's "not on the site table's VHL hosts" as the VHL
  domain, since an exact-table check would make that line impossible.
- **M1** (fold-in): §9 names `feat/v043-read-model`, `feat/v043-records-settings` and the v0.4.4 plan in progress, gives
  v0.4.4's planner one line, and T2 checks for `sites.rs` at start and at merge (D6, U6).
- **M2** (CR): T6 is marked CR and read by `contract-reviewer`, as v0.4.3 does for `surface.rs`; T9 reads the rest.
- **M3** (which sentence): D10 picks sentence 2 only with no school-host file and `created_by: blackboard`; `created_by`
  picks words, never the outcome; §7 tests both.
- **M4** (port, one rule): D5 refuses an empty port and §7 tests it; D8's `shell_open_link` calls the engine's form check.
- **M5** (gate): decided here: `app/tests/open_link.rs` moves from T1 to T7, written first; §9 states the gate per wave.
- **M6** (effort): T2 and T7 stay at high, tied to the map's credential question; medium named as the alternative.
- **M7** (feed tokens): U9 added, and T0 and D2's feed row point to it.
- **Fact-check, struct literals:** 14 corrected to 8, located (D3).
- **Fact-check, navigation filter:** D10 now names the one filter, on the mail sign-in popup (`mail.rs:596`), and the
  mail window's own note that it has none (`:479`).
- **Fact-check, roadmap cite:** D2.1's "Why" now quotes the table row at `:612`.
- **Fact-check, reference lines:** §5 now reads `coursework` `:37-57`, `ingest` `:85-101`, in that order.
- **Fact-check, `url` crate:** D5 now says "in the engine's graph", not "in the lockfile".
- **Missing, `wizard.js`:** §7's page test skips `wizard.js`, whose `.link` is the feed-connect reply.
- **Missing, head sha:** confirmed from the worktree's ref file as `d3374b64`; the Citations line names it.
- **Missing, agent models:** no change. §9 follows this worktree's CLAUDE.md (origin/main, the 2026-12-01 ruling at
  `CLAUDE.md:122-136`); the main checkout's table is the older one.

## 14. What round 2 changed

Review: `docs/reports/2026-12-02-v047-open-on-a-task-spec-rereview.md` (PASS WITH FIXES, round 2 of 2, the last).
- **m1** (`null` and `""`): D1 says a `link` of `null` or `""` reads as no link and counts as none in D4; D9 follows; §7's `surface` and `task_link` cases test both.
- **m2** (one guard): D4 names `links::source_may_set_link`, T2's, called by T3 and T5; T2's tests cover the absent, `null`, equal, differs and human cases once (§7, §9).
- **m3** (red tests and main): §9 says the lane merges to main as one PR after T9 with the workspace green, and waits for no tag (Quinn, 2026-12-02; PR #125).
- **m4** (feed only in config): D7 names the case as accepted, and §11 asks the pre-pilot pass about the word "yet".
- **m5** (malformed file): D10 picks sentence 2 when no school host can be read: no file, a file that does not parse, or a host that fails D5.
- **m6** (page test, VHL matcher, U4): §7's page test reads `.link` only as a true-or-false check; D2's VHL row uses D6's matcher with `*.vhlcentral.com`, and §7 adds `evilvhlcentral.com` and `vhlcentral.com.evil.example`; U4 gives the outcome if the host varies.
