PASS

Verdict: PASS WITH FIXES. Spec review, round 1 of 2, of `docs/specs/2026-12-02-open-on-a-task-design.md` (untracked, worktree
`v047-spec`, branch `docs/v047-open-on-a-task`, cut from origin/main `d3374b64`). Three important and seven minor
findings. Each one closes with an edit to the spec. None needs a redesign, and none is Critical.

## What holds

- **One line through `write`.** Create goes through the source's template plus `write::create`, which puts `id:` before
  the closing `---` (`engine/src/write.rs:483-496`; the insert rule is at `engine/src/ingest.rs:79`). Backfill goes
  through `write_literals`, journal first. No note is re-dumped. `to_literal` and the line-break refusal are cited
  correctly (`write.rs:225-242`, `:298-300`).
- **`surface` never writes.** D9 and §4 only read `state/school-host.json`, and §7 adds the file to the existing
  no-write case.
- **The three references.** `Row.link` is `skip_serializing_if = "Option::is_none"`, as `fit_text` is
  (`surface.rs:755-759`). No fixture note carries `link:` (I searched `engine/tests/fixtures/`), and
  `blackboard.ics` has no `URL` line, so the references keep their bytes and nothing is regenerated.
- **The opener takes an id, never an address.** It reads the note at click time and checks the link twice. It is on
  the console's list only. `account.rs` is untouched and `open_external` keeps its Google-only rule. The page never
  builds an `href` from a link. The §3 route table is thorough, and it names its two residual risks honestly.
- **Mail.** No writer emits `link:` today (`engine/src/mail/text.rs:73-184`). `link` is not in `AMENDABLE_FIELDS`
  (`approvals.rs:42-48`), so a mail amend card cannot set it. A tripwire test catches the first mail writer that
  adds one. A later mail link meets the same open-time host check.
- **`app/src/commands.rs` computes nothing new.** The command lives in a new `open_link.rs`, and its core calls the
  engine.
- **Contract list.** No contract-list file is edited. `write.rs`, `ids.rs`, `ledger.rs` and `sync.rs` are only
  called. `cloudmodel.rs`, `cloud_contract.rs` (left unchanged on purpose), `ingest.rs`, `coursework.rs` and
  `surface.rs` are off the list. No server-side field allow-list needs `link`.
- **Steer and rulings.** Nothing waits on accounts or wording. §11 lists two sentences on the privacy page and edits
  none. The production deploy and the tag wait for Quinn's word. The spec applies roadmap §5.13 and ruling 35
  ("Lock in opens it") as written and does not re-ask them. §12 asks two product questions, each with a
  recommendation. Q24 (Lock in's shape) is left alone.
- **Roles.** These match the dispatch's map: planner (Opus, xhigh), reviewer, test-writer, console-ui,
  cloud-engineer and integrator (Opus, high), and docs-keeper (Sonnet, high). Nothing delegated runs on Fable.
  M6 covers the two implementer tasks at `high`.
- **Cites checked against the worktree (31), all accurate except where a finding says otherwise:**
  `write.rs:225-242`, `:298-300`, `:483-496`; `ingest.rs:40-46`, `:79`, `:343-349`, `:513-531`, `:820-824`,
  `:831-867`, `:1186-1190`, `:1197-1248`; `coursework.rs:31-50`, `:184-200`, `:419-426`, `:456-509`,
  `:888-906`, `:912-940`, `:1112-1118`, `:2001-2006`; `eventaccept.rs:123`, `:155`, `:188`;
  `app/src/commands.rs:149`, `:213-233`; `app/src/main.rs:181`, `:270`; `account.rs:643-669`, `:2349-2371`;
  `open_folder.rs:10-13`, `:29-40`, `:58-91`; `surface.rs:729-763`, `:2186-2187`, `:2253-2263`; `journal.rs:416-421`;
  `passes.rs:254-259`; `cli.rs:470`; `sync.rs:1487`, `:2038-2072`; `commitments.rs:2230-2238`;
  `ingest-ics/handler.ts:3-6`, `:62`, `:79-82`; `cloudmodel.rs:1145-1159`; `cloud_contract.rs:620`, `:639`;
  `scaffold.rs:516`; `surface_oracle.rs:16-40`; `handler_lists.rs:132-139`; `ui_shell.rs:300`;
  `app/tests/open_folder.rs:184-186`; `mail.rs:596-597`; `tauri.conf.json:10`; `report.rs:48-53`, `:113`;
  `lockin.js:46-60`, `:131-140`, `:262-271`, `:322-328`; `home.js:153`; `router.js:86-90`. The roadmap's `:1984-1997`
  is the §6 heading through the F-22 row at `:1997`, which is fine. The `vhl.rs:14-16` cite is accurate, but it
  says the opposite of what D2 uses it for (I3).

## Important

### I1. Judge once: a hand edit is overwritten before `rank` can record it

**Where.** §2 D4, "Judge once holds" (spec lines 132-135); §6 item 4; §8 step 2.
**Conflicts with.** The slot order in CLAUDE.md: `sync → coursework → grades → ingest → judge → rank`.
`detect_external` runs only inside `rank` (`engine/src/cli.rs:470`). Coursework's update branch reads only the
on-disk value (`coursework.rs:465-509`).
**Failure scenario.** At 9:05 a student opens `tasks/<zybooks task>.md` in Notepad and changes `link` to a different
section on `learn.zybooks.com`. The 10:00 slot runs `coursework` first. `journal.human_edited(id, "link")` is
`None`, because no `rank` has run since the edit. The source's link differs from the note's, so coursework writes
`set link` as `agent:coursework.zybooks`, with the student's value as `old`. Then `rank` runs. `detect_external`
finds the disk equal to the journal's last value and records nothing. The student's edit is gone, and the
journal never shows that a human set it. The spec's sentence "A hand edit becomes such a record at the next
`rank`" only holds if no slot runs in between.

The same race makes §8 step 2 flaky. If a slot fires between the hand edit to `https://example.com/` and the look
at Details, coursework restores the zyBooks link and the refused line never shows.
**Fix.** In D4, a source writes `link` only when the note's on-disk `link` equals the journal's last known value
for `(id, link)`, with absent counting as equal to none. That is the value `detect_external` compares against.
When the two differ, the edit has not been journaled yet: leave the line alone and let `rank` record it. Add the
§7 case "a hand-edited link with no journal record survives a `coursework` run and an `ingest` run". Ingest's
title and due have the same gap today (`ingest.rs:831-867`). The spec should say that gap is not this release's.

### I2. Vault files can widen the allow-list, and D6 says they cannot

**Where.** §2 D6, "Nothing else: no host from the vault's config" (line 173); D7 (lines 187-194); §2 "The two
overriding rules"; §3, which has no row for this route.
**Conflicts with.** D7 itself takes the host from `config/ingest.yaml`'s `ics_url` whenever the feed was read from
it (`ingest.rs:1203`, `:1225-1244`). The allow-list's host is kept in `state/school-host.json`, a plain file
inside the vault folder. The dispatch's check is that the allow-list cannot be widened by vault content.
**Failure scenarios.**
1. A program, or a pasted "setup guide", sets `ics_url: https://evil.example/feed.ics` on an account vault. The
   file serves a valid ICS. One slot runs while `/ingest-ics` is unreachable. The fallback (`ingest.rs:1236-1239`)
   reads the URL from config, and D7 writes `{"host": "evil.example"}`. From then on, every task link on
   `evil.example` opens, including one brought by a synced note or a materialized card (§3 rows 2 and 9).
2. A harmless version of the same thing breaks the feature. A migrated vault still holds an old `ics_url` on a
   different host from the account's feed. During any cloud outage the file flips to the old host, and every
   feed task's Open turns into the "isn't one of your sites" line until the next good cloud run.
**Fix.** Take the host only from `/ingest-ics`'s `feed_host` and from the test seam. Every vault has an account,
since there is no free tier. On the `ics_url` paths, leave the file as it is. Then D6's sentence becomes true. In
§3 row 1, name `config/ingest.yaml` and `state/school-host.json` as local-writer routes, which are outside the
design, as a hand-edited note is. If the `ics_url` path stays, D6 must say so, and §3 needs a row for it and for
the flip.

### I3. VHL's host is constant in the link but discovered in the fetch (rule 1)

**Where.** §2 D2, the VHL row (line 84); D1's example; §10 U4.
**Conflicts with.** `engine/src/vhl.rs:14-16`: "The dashboard is on another host and must be discovered, not
constructed ... at a per-enrollment URL." The fetch reads the dashboard link from the landing page
(`vhl.rs:616-617`). The only `m3a` in code is one test constant (`vhl.rs:637`) and a comment, both from a single
account's capture. The spec cites `vhl.rs:14-16` as if it named a fixed host.
**Failure scenario.** A second student's VHL enrollment has its dashboard on another `*.vhlcentral.com` host. Every
link built for them is `https://m3a.vhlcentral.com/...`. Their Open lands on a host that does not hold their
section: a sign-in page or a 404. Nothing says why, because the link passes D5 and D6. This is a single-user
assumption in a vault byte that is written once and backfilled for good, because a source never removes or
rewrites an existing link unless it differs (D4).
**Fix.** Join `detail_url` to the origin of the dashboard link the fetch actually followed. On the local path,
`login_and_fetch_dashboard` holds it. On the account path, carry it beside `FetchedSource::Vhl`'s `html` and do
not post it. Give no link when that origin fails D5, or when it is not on the site table's VHL hosts. If it is a
valid VHL host missing from the table, Details shows D10's line, so the miss is visible. Widen U4: T0 records
whether the dashboard host varies, as a shape only.

## Minor

### M1. Fold-in and collisions are left to "whoever lands second" while the other lanes' plans are being written

**Where.** §2 D6 (line 171); §9, "Files that force an order".
**Conflicts with.** HANDOFF §1 on `docs/handoff-build-first` (`4b9a6a62`) shows the v0.4.4 plan being written now,
and v0.4.3's `feat/v043-read-model` touching `surface.rs`. v0.4.3's T12 moves `ui_shell.rs:300` from 73 to 78
and adds five names to `main.rs:270`.
**Failure scenario.** v0.4.4's T2 lands `sites.rs` second. Its plan never heard of `links.rs`, so the three hard-coded
patterns stay. A later site row is then signable but never openable. Or a fourth VHL host joins the table and
`links.rs` refuses it.
**Fix.** Name v0.4.3's two branches and the v0.4.4 plan in §9. Have the controller give v0.4.4's planner one line:
"if `links.rs` exists, fold its list into `sites.rs`". T2 should check for `sites.rs` at merge, not only at start.

### M2. `surface.rs` gets no contract-reviewer, though v0.4.3 gives every `surface.rs` diff one

**Where.** §9, T6 and T9.
**Conflicts with.** `docs/specs/2026-12-01-v043-shown-design.md:340-341`: "`contract-reviewer` (Opus, xhigh) reads the
diffs marked CR: every task that edits `surface.rs` (the oracle freezes its output)".
**Failure scenario.** The two lanes apply different review rules to the same frozen read model, and T6's diff goes to
`reviewer` alone.
**Fix.** Mark T6 CR, or say why v0.4.7's `surface.rs` change does not need it.

### M3. Nothing decides which refusal sentence Details shows

**Where.** §2 D10, the second sentence (line 253); §7, "with no state file, a feed link is refused with the ...
sentence".
**Conflicts with.** D6 says the open check cannot trust `created_by`. The spec never says what makes a link a
"feed link".
**Failure scenario.** §8 step 2 runs before T4 deploys, so there is no school host. A zyBooks task hand-edited to
`https://example.com/` shows "Knowlu can't open this link yet. It doesn't know your school's site." That is
wrong: that host will never open.
**Fix.** Show sentence 2 only when there is no school-host file and the note's `created_by` is the feed's
(`blackboard`). Otherwise show sentence 1. Say that `created_by` picks the words only, never the outcome.

### M4. Two D5/D8 precision gaps

**Where.** §2 D5, the port rule (line 153); §2 D8, "runs D5's rule itself" (line 219).
**Failure scenario.** `https://learn.zybooks.com:/x` (an empty port) is neither "absent" nor `:443`, so the two
implementers can disagree. "Itself" can also be read as a second copy of the rule in the app, which goes against
one rule in one place and against the app computing nothing.
**Fix.** Refuse an empty port, and add it to §7. Say that `shell_open_link` calls the engine's `links` form check,
the same function `openable` uses.

### M5. T1's tests keep the workspace from building until T7

**Where.** §9, waves 0-2.
**Failure scenario.** T1 adds `app/tests/open_link.rs`, which calls `open_link::*`. Until T7 merges, `cargo test
--workspace` does not compile, so T2, T3, T5 and T6 cannot show the workspace gate (CLAUDE.md: "0 warnings is
part of green").
**Fix.** Say each wave runs `cargo test -p knowlu-engine`, with the targets it names, until T7. Or have
`app/tests/open_link.rs` land with T7, written first there.

### M6. Two implementer tasks at `high`, with a reason the map does not name

**Where.** §9, T2 and T7.
**Conflicts with.** The dispatch's map: implementer at medium, high "where a silent error could leak a credential or
move money".
**Fix.** Keep high, and tie the reason to the map: a crafted string that reaches `ShellExecuteW` can start a program
as the student, and that program can read their Credential Manager entries. The alternative is medium.

### M7. A feed item's `URL` could carry a token into the vault

**Where.** §2 D2, the feed row; §10.
**Conflicts with.** `ingest-ics/handler.ts:3-6`: the feed's address is a capability. Links are synced, and they are
printed whole in Home's What changed (`surface.rs:2186-2187`).
**Failure scenario.** A school system's feed items link back with a token or session parameter in the query. The
token now sits in plain text in every task note, in the journal, in the account's copy and on screen.
**Fix.** Add U9: T0 records whether item URLs carry query parameters other than D2.1's, as a shape only. If they
do, the plan drops the query from feed links before D5.

## For Quinn

Nothing yet. Round 2 lists whatever is still open.
