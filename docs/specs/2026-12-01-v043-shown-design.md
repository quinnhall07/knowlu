# v0.4.3: what Knowlu already knows, shown (design note)

**Status, 2026-12-02.** Quinn answered the five questions in "Questions that are Quinn's" as recommended; each answer
is recorded under its question. No decision changed.

**Status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-v043-review.md`. Re-review: `docs/reports/2026-12-01-v043-rereview.md`,
verdict PASS. Open items applied as worded after the re-review; not reviewed again. Written by `planner` (Opus 5.5, xhigh).

**Size: Lane.** Three Contract pieces have one-page plans of their own:
- T-04: `docs/plans/2026-12-01-v043-t04-end-this-class-plan.md`
- F-23: `docs/plans/2026-12-01-v043-f23-update-times-plan.md` (new in r2, review I2)
- M-03/M-04: `docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md`

**What governs it:**
- Roadmap §5.9 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1217-1245`).
- The roadmap's constraints 1, 2, 6, 8 and 10 (`:512-516`, `:529-534`, `:547-549`, `:552-554`) and stop rule 8.2.2
  (`:2312-2313`).
- The two facts the roadmap leaves for this note (`:2251`).
- The v0.4.0 note cut F-08, F-12, F-13, F-17, F-20, F-23 and F-25, never to be shown as coming
  (`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:94-105`). This lane brings those seven back. T-04, T-21, the
  salvage slices and the riders were never in that table.

**Code was read at origin/main `bf0e0ffb`.** v0.4.2's Done fix (PR #99), Open folder (F-24), H-17 and the
console-count pin (`183113e3`) are merged there (PRs #97, #99, #100, #101). This note's worktree is at `d550ea45`, so
the files those PRs changed were read in worktree `v042-done`, which is `bf0e0ffb` plus `de975cfe`, the judge's auth
fix (since merged as PR #110; it touches no file cited here). In `engine/src/surface.rs`, every line from about 1934 on
sits 77 lines later than at `d550ea45`. Line numbers for `surface.rs`, `app/src/main.rs`, `router.js`,
`pages/settings.js`, `carried/sources.js`, `app/tests/ui_shell.rs` and `app/tests/handler_lists.rs` are `bf0e0ffb`'s;
every other file cited was outside those PRs (`git diff --stat d550ea45 origin/main`, as round 1 reports it). origin/main
is now `64e6b302`, with every v0.4.2 small fix merged; what that moved is §8, item 2.

## 0. The two facts the roadmap left open (`:2251`)

1. **Where each source's last-read time is kept (F-17).**
   - Grades: `grades_status.fetched_at` (`app/src/grades.rs:375-395`). Settings already shows it
     (`app/static/js/carried/sources.js:67`).
   - Mail: the service's mailbox row carries `last_received_at` (`cloud/supabase/functions/mail/handler.ts:329`), and
     `mail_status` returns those rows (`app/src/mail/commands.rs:34-86`).
   - zyBooks and VHL: every coursework run record has one step per source (`engine/src/coursework.rs:1977-1999`).
   - The calendar feeds: rank's `calendar` step carries every feed warning, one per line (`engine/src/cli.rs:778-783`).
     A feed that could not be read says `{name}: fetch failed …` (`engine/src/calfeed.rs:1156`, `:1163`) or
     `{name}: no ics_url` (`:1146`).
   - The school's LMS feed: nowhere. `ingest` writes no run record, to match the Python engine
     (`engine/src/ingest.rs:1095-1098`). D4 adds one.
2. **Whether a change to the update times goes through `write`, and whether `config/` syncs: neither.**
   - `config/runners.yaml` has no frontmatter, so `write` cannot edit it: `write` only does single-line surgery on a
     note's frontmatter (`engine/src/write.rs:284-445`).
   - `config/` is not a note folder (`engine/src/ids.rs:23-24`), so sync never carries it.
   - The closest precedent for a line edit to a `config/` file with no journal record anywhere is
     `scaffold::restore_capability_url`, which replaces one line of `config/ingest.yaml` (`app/src/scaffold.rs:629-651`).
     `coursework.rs:1290-1298` also edits that file by line, but its audit trail is the approval card, journalled
     through `write`.
   - Saving new times changes bytes a vault already holds, so F-23 is Contract (roadmap `:1229`; stop rule 8.2.2). D6
     decides how the file is edited, and F-23's plan pins it.

## 1. Decisions

**D1. F-08: the week's unconfirmed events go in a new region, `calendar_events`, filled only on the horizon views.**
- **What:** `State` gains `calendar_events: Vec<…>` with `#[serde(skip_serializing_if = "Vec::is_empty")]`, filled
  only when `horizon` is `Some` (`engine/src/surface.rs:2497-2503`). The Calendar polls view `all`
  (`app/static/js/router.js:25`). A row is `{date, start, end, title, all_day}` (`CalEvent`,
  `engine/src/weekcal.rs:59-63`), for every snapshot event dated after today, to the snapshot's end (28 days from its
  fetch: `calfeed.rs:48`, `:272-279`).
- **Which events, day by day:** `the_day`'s own rule, applied to each later day *d*. A timed event is left out when it
  has exactly the unclamped span of a commitment active on *d* whose span reaches into *d*'s window
  (`surface.rs:1226-1248`). A commitment wholly outside the window does not hide its event (NEW-1, `:1218-1221`). The
  page then filters later days as it filters today: it drops a busy item with a commitment occurrence's title that
  sits inside that occurrence (`app/static/js/pages/calendar_data.js:84-94`). So a later day draws as it will on the
  day itself. Today stays `the_day`'s, untouched.
- **Why not copy `list`:** constraint 6 says "never emitted on the today view, as `list` is" (`:531-532`), but `list`
  is an `Option` with no skip (`surface.rs:2419`), and all three references hold `"list": null`. Copying it would add
  a key to the today view and move all three. A `Vec` filled only off-today and skipped when empty can never reach it.
- **The page:** `calendar.js` draws other days' unconfirmed events the way it draws today's (today only now:
  `app/static/js/pages/calendar.js:9-10`, `calendar_data.js:88-94`); all-day ones go in the Due lane. Days before
  today or past the snapshot show none; the snapshot does not hold them.
- **Cost:** no new file is read, because every view already loads the snapshot (`surface.rs:240-243`). But the region
  rides every `all` poll: Tasks, Calendar, Classes and the class page (`router.js:25`). That is up to 27 days of
  events, a few kilobytes for a busy calendar (`unverified`; T1 measures it). It also enters `revision`
  (`surface.rs:2547`). The snapshot changes only when `rank` rewrites it (`calfeed.rs:1175`), so it repaints the
  other three pages at most once a slot. `contract-reviewer` reads the engine diff (`:1224`).

**D2. F-12: "Needed on the rest", from points, shown only where the gradebook can work it out.**
- **What:** `CourseGrade` (`engine/src/grades.rs:705-720`) gains `reach`, skipped when `None`. It is computed only on
  basis points (`grades.rs:307-311`), with at least one graded item that counts and at least one counting item left
  worth more than 0.
- **What is left, and what is missed:**
  - Left: `NeedsGrading` and `InProgress` (turned in, waiting for a mark), and `NotSubmitted` whose due has not
    passed.
  - Missed: `NotSubmitted` whose `due` is before now. Grade notes hold `due` as vault-local wall time
    (`grades.rs:228-232`). A missed item counts as possible points with 0 earned, never as left. An item with no due,
    or a due that does not read, counts as not yet due.
  - `Exempt` and `Removed` never count (`:77-84`).
  - So `course_grades` takes the vault-local `now`. `build_state_with` passes the `civil` it already has
    (`surface.rs:2486`, `:2535`).
- **Why missed work counts as 0:** an item past due and not turned in is lost unless the teacher reopens it. Counting
  it as still open would show "B+ needs 94.0" to a student for whom B+ is already out of reach (review I6). The ring
  keeps the grades spec's rule of graded items only (`grades.rs:294-311`); only this line counts missed work.
- **The sum:** E is the points earned over graded counting items. P is the points possible over those items plus the
  missed ones. R is the points possible over the items left. For each floor *f* of the default scale
  (`grades.rs:269-286`) the need is (*f*·(P+R)/100 − E) / R × 100. `reach` holds:
  - `remaining`, the count of items left;
  - `missed`, the count of missed items (0 when none);
  - `letters`, a `{letter, need}` for each need above 0 and at most 100, highest first, at most four, to 0.1;
  - `secured`, the highest letter whose need is 0 or less.
- **Why points only:** an overall-only gradebook has no item points, and weights are v0.4.12's (`:617`). Where `reach`
  is absent nothing is drawn. The mockup's "Add syllabus" state (`.superpowers/design/website/app/classes/js/class.js:669-723`)
  would show a thing as coming (constraint 1, `:512-513`) and is not built.
- **Why the counts:** a gradebook lists only posted columns, so "the rest" is posted but not graded. The caption says
  so ("On the 4 items not graded yet"), and adds "2 missed items count as 0" when there are any.
- Hidden with every other figure when the student hides grades (ruling 6, `class.js:16`). How many target letters is
  Question 1.

**D3. F-13: category averages, unweighted.**
- `CourseGrade` gains `categories`, skipped when empty.
- For each category: the points earned and possible over graded items that count and are worth more than 0, and their
  percent. Missed items are left out here, as they are from the ring; this is where the student stands, not what is
  left.
- A category with no graded item has no percent and reads "Not graded".
- Items with no category are left out of this list. They still count toward the class's grade.
- Shown whatever the basis. Weighted shares come in v0.4.12 (`:617`).
- Neither D2 nor D3 can change a reference:
  - no fixture vault has a `grades/` note (`engine/tests/fixtures/vault-*/grades/` is empty);
  - `grades` is skipped when it is empty (`surface.rs:2441-2445`);
  - no reference holds a `grades` or `courses` key.

**D4. F-17: every source's last-read time, a run record for `ingest`, and the rows that show them.**

| Source | The time shown is |
|---|---|
| Grades | `fetched_at`, already shown |
| Mail | each mailbox's `last_received_at`, read as "Last message …" |
| zyBooks, VHL | the end of the newest `coursework` run in which that source's step counts (the rule below) |
| Each calendar feed | the end of the newest `local` (rank) run whose `calendar` step has no line starting `{name}: fetch failed` (`calfeed.rs:1156`, `:1163`) or `{name}: no ics_url` (`:1146`). Any other line about the feed, such as a skipped event (`:1170`), comes from a feed that was read |
| LMS feed | the end of the newest `ingest` run whose `lms` step is ok (new) |

- **The `ingest` record.** `ingest` writes `start_run(vault, "ingest", …)` once its fetch has returned, then one step,
  `lms`, then `end_run`, all through `runs.rs`'s existing functions (`engine/src/runs.rs:130-151`, `:158`,
  `:217-269`). The step names no school.
  - Every return after `start_run` writes the step and `end_run`. A cloud failure with no local address
    (`ingest.rs:1150-1159`, exit 1) and a failed fetch (`:1246-1249`, exit 1) are WARN steps whose message is the
    printed line. A parsed feed is ok.
  - Nothing is written when there was nothing to read: an unreadable config (`:1195-1208`), no address and no account
    (`:1226`, `:1242`; the app leaves `ingest` out then, `app/src/scheduler.rs:260-262`), or an account with no LMS
    feed (the 404 arm, `ingest.rs:1147-1149`, exit 0).
  - The run starts after the fetch so that the no-feed answer writes nothing. Its start time is a few seconds late,
    which nothing reads for this runner (`expected_status` knows only `runners.yaml`'s runners, `runs.rs:455`).
  - Exit codes and printed lines do not change. The journal keeps the caller's `run_id`, as coursework's does
    (`coursework.rs:1896-1900`); the scheduler passes none (`scheduler.rs:539`). No `runner-log.md` line.
- **Why Lane:** the record's shape, keys and writers are unchanged, and no existing record changes ("no new key",
  `coursework.rs:2003-2006`). A new runner name has a precedent (`coursework.rs:1891-1894`), and it can never read as
  missing. Run records are a contract with existing vaults, so `contract-reviewer` reads it.
- **A zyBooks or VHL step counts** when it is ok and either its run ended ok or its items count is above 0, because a
  run that fails as a whole leaves both steps ok with no items (`coursework.rs:1972-1976`).
- **How Settings gets it:** a pure `runs::source_reads(vault)` reads `config/ingest.yaml` and the last 14 days of run
  records (`Runs::read` with a bound, `runs.rs:116-118`). A read-only command, `source_reads`, serves it when Settings
  opens, never on the poll. It is not in `State`, so no reference moves. A source with no good read in 14 days reads
  "Not read in the last 14 days".
- **Where it shows.** Settings, Sources has rows for Blackboard, Google and School email only (`sources.js:29-41`).
  - Blackboard keeps its time. Each mailbox row gains "Last message …".
  - T13 adds one plain row for each source the vault's config names and Settings has no row for: zyBooks and VHL when
    `enabled` (the engine's own test, `coursework.rs:1078`); each calendar feed with an address, `cloud:` markers
    included; and the LMS feed when the vault has an address or an `ingest` run record.
  - Such a row shows a name and its read time, and nothing else: no control, no connected or not-connected state.
    Those are v0.4.4's (SA-02, F-26, F-27; roadmap `:1255`). Labels name no school.
  - v0.4.4's design (`docs/specs/2026-12-01-sources-in-the-console-design.md`, worktree `v044-spec`, r2 after its
    review r1) adds one row per site after the rows Settings has (its D6.2). A site's `id` is its run step's name (its
    D1 and D1.1), and T13 keys its zyBooks and VHL rows by that same name (`zybooks`, `vhl`). So v0.4.4's site row can
    replace T13's row with the same `id`, and a site never has two rows. v0.4.4's D6.2 does not say so yet; the
    cross-document read (last section) asks it to, with a page check that no site has two rows.
- **Side effects, accepted:**
  - Runs' recent list (10 runs in 48 hours, `surface.rs:2041`, `:2068-2070`) fills faster.
  - Between `ingest`'s end and rank's, the topline's "generated by" and delta's fallback (`surface.rs:394-430`,
    `:2204`) can read `ingest`'s end, as they can coursework's now.
  - A failed `ingest` is an amber row in Settings, Status (`carried/status.js:248`) and adds one to `warn_count`
    (`surface.rs:2079-2080`), as a failed coursework run does. The tray is already amber for it today, because `ingest`
    exits 1.
  - The Python-parity comment (`ingest.rs:1095-1098`) is rewritten.
  - v0.4.5's route health builds on this (`:1227`).

**D5. F-20: Done reaches back a term, loaded when the student asks.**
- This builds on v0.4.2's `closed_this_week`, now merged (PR #99; `surface.rs:1891-2011`). That function becomes
  `closed_within(vault, now, days, journal)`, and `State` keeps its 7 days.
- A new read-only command, `closed_tasks`, returns 120 days in the same row shape, with Undo. The page loads it from
  "Show earlier" at the foot of Tasks, Done.
- Why only on request: `State` reads bounded slices of the journal (the closed list's seven days, `surface.rs:1901`,
  `:1917`; delta's since-last-visit, `:2214-2216`), and reading 120 days on every poll would cost more than anything
  else in it.
- Why 120 days: it covers a 16-week term.
- It is built on `bf0e0ffb`, which has the merged fix, and held until v0.4.2's tag like everything else.

**D6. F-23: the update times are one line of `config/runners.yaml`, rewritten in place. Contract, with its own plan.**
- **What:** a new `runs::set_local_times` replaces only the `local` entry's `times: [...]` line, in the wizard's shape
  (single-quoted `HH:MM`, comma and space: `app/src/scaffold.rs:656-668`). Commands: `update_times` reads the times
  (`load_runners_config`, `runs.rs:297-342`); `set_update_times` writes them.
  - It reads the file's raw bytes and keeps that line's own ending. Not `pystr::read_text`/`write_text`, which would
    rewrite every line's ending (`engine/src/pystr.rs:84-97`). The wizard wrote the file through `write_text`, so it
    is CRLF on Windows (`scaffold.rs:726-731`, `:767`).
  - **This edit falls under draft A's C3, its in-place sentence.** C3 now reads "Each note, config file and journal or
    ledger line Knowlu writes takes the line ending of the system that writes it: CRLF on Windows, LF on a Mac. A
    one-line edit made in place keeps that line's own ending and every other byte."
    (`docs/specs/2026-12-01-amendment-draft-a-mac.md:125-127` and its amendment's (5), `:235-237`, worktree `draft-a`,
    r2 after its re-review, unsigned). C3 names this edit as its example of an edit in place (`:145-148`). So a CRLF
    `runners.yaml` stays CRLF on a Mac. That file can only arrive on a Mac in a vault copied by hand (C3's mixed case,
    `:136-138`), because `config/` never syncs (§0, fact 2), and the engine reads either ending (C3). If draft A's C3
    changes again before it is signed, D6 is checked against the signed words.
  - It writes beside the file and renames over it. The scheduler re-reads the file every tick
    (`app/src/scheduler.rs:1172`, via `local_runner`, `:558-560`), and a half-written file would read as "no runners"
    or as Script mode (`runs.rs:297-309`, `:353-366`), switching updates off with nothing said.
  - No journal record (§0, fact 2). A new time takes effect within a minute, with no restart.
- **Why Contract (review I2):** the edit changes bytes every wizard-made vault holds, and the marker below is a new
  vault file that `expected_status`, a function ported from Python, reads. Roadmap `:1229` and stop rule 8.2.2 make
  that Contract. The plan is `docs/plans/2026-12-01-v043-f23-update-times-plan.md`; T6 waited for its review (PASS).
- **What a save accepts (review I3):** one to three times, each `HH:MM` from 00:00 to 23:59, no repeats, at least
  three hours apart counting across midnight. Anything else is refused by name, and nothing is written.
  - Why a limit: every slot runs `judge` in our cloud and signs in to each school site. The product has been sized at
    two a day: the wizard writes two (`app/static/js/wizard.js:97`, `:149`, `:299`), and the mail service runs "twice
    a day per account (aligned to the student's slots)" (`docs/specs/2026-09-09-knowlu-cloud-design.md:162`). The
    mockup shows three (`.superpowers/design/website/app/settings/index.html:98`). Ten slots a day would be five times
    the model cost and ten school sign-ins a day, which can get a school account locked.
  - The limit is Quinn's to confirm (Question 3). The plan builds the recommendation.
  - The wizard checks only for control characters (`scaffold.rs:484-489`, `:656-662`), so a vault may already hold
    times these rules refuse, such as 12:00 and 13:00 or a typo. Settings shows what the file holds, the scheduler
    keeps running it, and the rules apply only to a new list the student saves.
- **The amber Runs row is near-certain, not an edge:** `expected_status` builds the last 24 hours of due times from the
  **current** times (`runs.rs:374-418`, `:437-502`). Moving 18:00 to 08:00 at 10:00 leaves today's 08:00 "missing" for
  about 22 hours; moving 07:00 to 11:00 leaves yesterday's 11:00 "missing" until 11:00 today. That is an amber row in
  Settings, Status (`carried/status.js:242-246`), a line in the diagnostics (`app/src/tray.rs:187-190`) and
  `warn_count` (`surface.rs:2079-2080`, `:2527`).
- **The fix:** the setter also writes a generated `state/schedule-changed.json` through `ledger::dumps_value`. It
  carries the time of the save and, as `was`, the times on the list without a break since before any save in the last
  24 hours, for example `{"local": {"at": "<UTC ts>", "was": ["12:00", "18:00"]}}`. `expected_status` drops a due time before `at` only when
  its `HH:MM` was not in `was` (re-review N2). So a time the student kept is judged as today: if yesterday's 18:00 did
  not run and the student moves 12:00 to 09:00 and keeps 18:00, that 18:00 still reads "missing". With no file (every
  existing vault, every fixture) nothing changes. Rejected: a key in `runners.yaml` (a format change); the file's
  mtime (not deterministic, and it would empty vault-full's expected rows); a new record kind in `state/runs/` (a
  contract ledger).
- **After saving:** a new time that already passed today with no run runs at once, because a late slot is still owed
  (`engine/src/schedule.rs:40-56`); then the new times hold. Settings says "Saved. Knowlu updates at 08:00 and
  18:00." Question 2.
- **Changed 2026-12-02 (the F-23 re-check):** a time added by a save in the last 24 hours is judged only from the latest
  save. So a miss between two saves made the same day can go uncounted, and the marker never shows a false amber
  (`docs/reports/2026-12-02-v043-records-settings-recheck.md`). Revisit only if per-time history is ever wanted.

**D7. F-25: Export writes one zip of the student's notes into a folder the student picks.**
- New: `backup::export(vault, dest_dir, today)`. It zips the note folders (`ids::NOTE_FOLDERS`, `ids.rs:23-24`) and
  `profile/` into `<dest>/Knowlu export <date>.zip`, deflated as a snapshot is (`engine/src/backup.rs:127`).
- **It leaves out `config/` and `state/` (review I1).** A backup copies both (`backup.rs:20-25`), because it goes to the
  student's own storage (`:5-6`). An export is a file a student may hand to someone.
  - On a vault with no account, `config/ingest.yaml` holds the LMS feed's address and the private calendar address
    word for word (`scaffold.rs:511-519`, `:537-540`; also restored there by `restore_capability_url`, `:629-651`).
    The code calls such an address "a credential in all but name" (`:511-512`) and scrubs it from errors
    (`calfeed.rs:985-994`). Whoever holds one can read the student's whole calendar until the link is reset.
  - `state/` holds `state/calendar-series.json`, which never leaves the device (`CLAUDE.md`), the journal and other
    generated files.
- **Local commitment cards stay out too, unless Quinn rules otherwise (Question 4).** `approvals/` goes in, except a
  card whose `kind` is in `commitments::LOCAL_CARD_KINDS` (`commitment-ask`, `commitment-check`;
  `engine/src/commitments.rs:27`), named as sync names it (`engine/src/sync.rs:528`), never copied. `CLAUDE.md` says
  these cards never leave the device, with no scope limited to sync, and an export is a file a student may hand to
  someone. They hold only guesses the student has not decided; what the student confirmed or declined is in
  `commitments/`, which the export carries. A backup keeps them, because it stays on the student's own storage.
- If the zip's name is taken it uses ` (2)`, then ` (3)`. It never overwrites.
- Why not reuse `snapshot`: it writes to `<target>/<profile_id>/snapshots/<today>.zip` and stops early if today's
  exists (`backup.rs:117-140`). That suits a backup, not a file a student hands to someone.
- **The page picks the folder (review M7).** It calls `onboarding::pick_folder`, which is in the console list
  (`app/src/main.rs:270`), as Backup folder's Choose does (`app/static/js/pages/settings.js:490`), then calls
  `export_vault(dest)`. The command computes nothing. Settings, This computer (`settings.js:116-122`) then says
  "Exported to <path>".
- Exporting account data stays where it is (`:1230`).

**D8. T-21: a class keeps the colour it first had, with no new field.**
- **The rule:** order course notes by the vault-local date of their first `create` journal record (the wizard writes
  one per class, `scaffold.rs:842`), then by slug. A note with no `create` record goes after the dated ones, by slug.
  In that order each takes slot c((i mod 16)+1). An active class whose slot an earlier active class holds takes the
  next slot after it, wrapping from c16 to c1, that no earlier active class holds. With no such slot it keeps its own
  and shares a colour, as the seventeenth class does today (`surface.rs:2302`). An ended class always keeps its own.
- **Where the order comes from (review I4).** `rank` writes a generated `state/course-order.json`: each course slug
  with the date of its first `create` record, through `ledger::dumps_value`, written beside and renamed over as
  `grades.rs:575-588` does. `courses()` reads that one small file on each page build; a slug the file lacks goes after
  the dated ones, by slug; with no file it uses slug order, today's rule. So the poll never reads the journal. `rank`
  reads the whole journal once a slot, and writes the file only when `courses/` holds a note, so no fixture vault gets
  one.
- **Why a file is still Lane:** it is a cache. `rank` rebuilds it from the journal every run, so deleting it changes
  nothing after the next slot, and no later version has to keep reading it. D6's marker is different: it records an
  event nothing else holds.
- **Why:** today's slots go by slug over every note (`surface.rs:2377-2381`), so a new term's classes reshuffle the
  current ones (the term inventory's T-21 row, `.superpowers/sdd/2026-11-21-v04x-roadmap/term-rollover.md:31`).
  - Wizard-made classes share one date, so every wizard-made vault keeps exactly its colours.
  - A class added later sorts after, so adding a class moves no colour, and a past class keeps its own, as the mockup
    shows.
  - Ending a class moves no colour, with one exception: in a vault of more than sixteen classes, ending a class can
    move a later class that shares a colour into the slot it frees, and gives a bumped class its own slot back
    (re-review N1).
  - A class note made by hand has no `create` record and goes after. A vault with one may see its other classes go back
    to the colours they had before it was added.
    *(Changed 2026-12-02, T17's review: in a wizard-made vault this holds only until `rank` next runs. That run gives the
    note its `id` and journals an `op: create` for it, stamped with the file's modified time, so from then on the order
    file dates it like any class added that day; `docs/surface/anatomy.md` §3.17 has the rule as the code runs it. A
    `rank` test that pins it is owed, and is built on this branch before the lane's pull request.)*
  - A stored colour would be a new course-note field (vault format, Contract): rejected.
- **What else changes with it:** `the_seventeenth_course_wraps_to_c1` (`surface.rs:5796-5812`) passes unchanged:
  seventeen active classes leave no free slot, so the seventeenth keeps c1. The slot rule's doc comments
  (`surface.rs:2302`, `:2319`, `:2333-2335`) and `docs/surface/anatomy.md` §3.17 are rewritten with it (T8, T17).
- **References and cost:** no fixture vault has a `courses/` note, so no reference can move. Stop condition: if
  `rank`'s journal read adds more than 500 ms to a slot on a made-up 730-day journal, the implementer stops and
  reports.

**D9. T-04, "End this class", is Contract, with its own plan.**
- The bytes are pinned: the console's `set_fields` writes `status: archived` without quotes. That matches the wizard's
  `status: active` (`scaffold.rs:836`) and every status the console writes today (`app/src/commands.rs:152`,
  `:205-211`).
- An amendment card would write it quoted (`engine/src/approvals.rs:551`, `:567-574`); nothing changes that in v0.4.3.
- It waits on draft D's D1 only. v0.4.2's Done fix is merged, and its closed list holds tasks only
  (`surface.rs:1876-1889`), so an ended class never shows in Done.

**D10. Salvage slice 1: a toolchain trap, and binary file types in `.gitattributes`.**
- `docs/reference/toolchain.md` gains the six-line "os error 193" trap.
- `.gitattributes` gains `*.woff2`, `*.ttf` and `*.png` as binary, merged by hand with main's `*.ico` and `*.rgba` lines
  (the salvage map, and the facts file). Git already reads all 52 such tracked files as binary (`i/-text` in the
  review's `git ls-files --eol`), so the lines change no byte (review M1).
- Small, done by `mechanical`.

**D11. Salvage slice 2: a bounded uid pin.**
- Taken from `d04dfcf3`: `is_pin_form`, `uid_claims`, and the first pass's `uid.contains` becoming `uid_claims` at
  `ingest.rs:276`. The `course_exclude` changes are left out.
- Its tests are the ones inside `ingest.rs` from `bd1dcc4e`. That commit's `engine/tests/ingest_exclude.rs` tests
  `course_exclude` and stays out (review M1).
- Students see fewer items on the wrong class in vaults that have `_d_d` pins (the salvage map).
- `judge` shares this matcher (`ingest.rs:258-265`), so `judge`'s first-tier course match changes too, and its tests
  must pass.
- Small, done by `implementer`.

**D12. M-03/M-04 is Contract, with its own plan.**
- No work starts before draft A is signed (constraint 10, `:552-554`). *(Changed 2026-12-02: no longer; Quinn's answer in §4 sets draft A's signature in the pre-pilot pass, and the work is built on Quinn's rulings. The plan still needs its one review before it is built.)*

**D13. Named here, not designed.**
- **H-19:** an out-of-credit answer spends no attempt, and a lapse is undone inside a grace period.
  - It is cloud work, Small to Lane (`:1236`).
  - `cloud-engineer` (Opus 5.5, high) owns it, and the main session deploys it.
- **BR-03:** the weekly red-team run, on branch `security/redteam-live`, PR #77 (`:2399`).
  - It can be finished once Quinn makes its capped key.
  - The main session owns it, with `cloud-engineer` (Opus 5.5, high).

## 2. Tasks

"Opus" and "Sonnet" below mean Opus 5.5 and Sonnet 5.5 (the 2026-12-01 ruling). Nothing delegated runs on Fable.
- `reviewer` (Opus, high) reads every diff that is not marked CR.
- `contract-reviewer` (Opus, xhigh) reads the diffs marked CR: every task that edits `surface.rs` (the oracle freezes
  its output, `:1224`), run records, and the three Contract plans.

| # | Piece | Files | Agent (model, effort) | Why that agent |
|---|---|---|---|---|
| T1 | F-08, the region | `engine/src/surface.rs` | `implementer` (Opus, medium), CR | read model, specified (§5.9 `:1240`) |
| T2 | F-08, the page | `pages/calendar.js`, `pages/calendar_data.js`, `app/tests/ui_calendar.rs` | `console-ui` (Opus, high) | `app/static` |
| T3 | F-12, F-13 | `engine/src/grades.rs`; the one call in `surface.rs` (`:2535`) | `implementer` (Opus, medium), CR | engine, specified |
| T4 | F-12, F-13 on the class page | `pages/class.js`, a `ui_*` test | `console-ui` (Opus, high) | page |
| T5 | F-17, record and reader | `engine/src/ingest.rs`, `engine/src/runs.rs` | `implementer` (Opus, medium), CR | run records |
| T6 | F-23, the setter and marker | its plan | `implementer` (Opus, medium), CR | Contract, off the contract list (the plan says why) |
| T7 | F-25, export | `engine/src/backup.rs` | `implementer` (Opus, medium) | engine, specified |
| T8 | T-21 | `engine/src/surface.rs` (the reader, the order), `engine/src/cli.rs` (one call in `rank`) | `implementer` (Opus, medium), CR | engine, with a cost check |
| T9 | Slice 2 | `engine/src/ingest.rs` and its tests | `implementer` (Opus, medium) | carries code from a branch and splits tests |
| T10 | Slice 1 | `.gitattributes`, `docs/reference/toolchain.md` | `mechanical` (Sonnet, medium) | a specified union of lines |
| T11 | F-20, engine | `engine/src/surface.rs` | `implementer` (Opus, medium), CR | built on v0.4.2's function |
| T12 | The five commands: `source_reads`, `update_times`, `set_update_times`, `export_vault`, `closed_tasks` | `app/src/commands.rs`, `app/src/main.rs`, `app/tests/commands.rs`, `app/tests/handler_lists.rs` (one test per command: in the console list, not the wizard's, as `:132-139` pins `open_vault_folder`), `app/tests/ui_shell.rs` (the console count at `:300` moves from 73 to 78) | `implementer` (Opus, medium) | one task, because all five edit the console list at `main.rs:270` |
| T13 | Settings: read times and the new source rows, update times, Export | `carried/sources.js`, `pages/settings.js`, `app/tests/ui_settings.rs` | `console-ui` (Opus, high) | page |
| T14 | Tasks: "Show earlier" | `pages/tasks.js`, a `ui_*` test | `console-ui` (Opus, high) | page |
| T15 | T-04 | its plan | `contract-engineer` (Opus, xhigh) for the write and check; `console-ui` (Opus, high) for the control; CR | vault format (roadmap `:1231`) |
| T16 | M-03, M-04 | its plan | `contract-engineer` (Opus, xhigh), CR | a contract-list test |
| T17 | Docs | `docs/surface/anatomy.md` (§3.13, §3.14, §3.16, §3.17 with D8's slot rule, and the new region), `docs/reference/app.md` (commands, with the handler counts recounted from 73 / 30 / 92 at `:7-17`), `docs/reference/engine-commands.md` (`ingest`'s record, `runs`) | `docs-keeper` (Sonnet, high) | reference docs |
| T18 | The merge train | all branches | `integrator` (Opus, high) | after v0.4.2's tag |
| T19 | The live proof (§6) | none | the main session | no subagent holds a session |

## 3. What can be built at the same time, and what forces an order

**v0.4.2's merged code is the base.** PRs #97, #99, #100 and #101 already edit `app/src/main.rs` (the console list),
`pages/settings.js`, `carried/sources.js`, `app/tests/ui_settings.rs`, `app/tests/handler_lists.rs`,
`app/tests/ui_shell.rs`, `app/tests/ui_calendar.rs`, `router.js`, `pages/class.js`, `pages/tasks.js` and
`engine/src/surface.rs` (review I5). Every task is built on `bf0e0ffb` or later, so none of those is a conflict. The
rest of v0.4.2's small fixes have merged since (origin/main `64e6b302`, §8 item 2). Of the files this note cites, the
re-review found only `pages/class.js` and `app/tests/ui_shell.rs` changed again, by PR #111; `integrator` still checks
at v0.4.2's tag.

Files that force an order among this lane's tasks (one after the other, on one branch or rebased):
- **`surface.rs`:** T1, then T3's one call, then T8, then T11, then T15's `id`.
- **`runs.rs`:** T5, then T6.
- **`ingest.rs`:** T9, then T5. T9 goes first because its change is the smaller one.
- **`commands.rs`, `main.rs:270`, `handler_lists.rs`, `ui_shell.rs`:** T12, then T15's check in `set_fields`
  (`commands.rs` only).
- **`class.js`:** T4, then T15's control. T4 rebases on `fix/v042-console-smalls-2`, now merged as PR #111, which
  changed the page's grade read-time helper (re-review N4); T15's control follows T4. T18 covers any later move.
- **`settings.js`, `sources.js`, `ui_settings.rs`:** T13 alone.
- **`tasks.js`:** T14 alone. **`cli.rs`:** T8 alone.

What runs at the same time:
- **Group A:** the chain T1 → T3's call → T8 → T11; T3's `grades.rs` half; the chain T9 → T5; T7; T10.
- **Group B, after the engine tasks it needs:** T2 after T1; T4 after T3; T14 after T11 and T12; T6 after T5 and
  its plan's review; T12 after T5, T6 and T7; then T13.
- **Group C, after a signature:** T15 (draft D), T16 (draft A). *(Changed 2026-12-02: T15's draft D is signed; T16 no longer waits for draft A's signature, see §4.)*
- At most four builds at once (constraint 12, `:558`).

## 4. What can be built now, and what waits

**Changed 2026-12-02; this paragraph governs where the text below differs.** Asked whether finished work waits for a
v0.4.2 release, Quinn answered: "Merge as it passes, tag later (Recommended)". So no task below is held for v0.4.2's
tag: each merges to `main` on green CI and a passing review (`HANDOFF.md` §1; the roadmap's dated marker at
constraint 2). Draft D was signed on 2026-12-02 as Amendment 2026-11-21d, so T15 no longer waits for a signature and
is built after both task groups. Whether T16 waits for draft A's signature is with Quinn (asked 2026-12-02,
unanswered here); until the answer, T16 waits, and so does the M-03 plan it is built from.

**Changed 2026-12-02, after the paragraph above; this one governs where the text below differs.** Quinn answered the
question that paragraph left open. Asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school
sign-in): Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." So T16 no longer waits for draft A's signature: it and the M-03 plan are built on Quinn's rulings,
and draft A is signed in the pre-pilot pass. The M-03 plan still needs its one review before it is built. T15 and draft D
are as the paragraph above says.

Built and reviewed now on `bf0e0ffb` or later (`64e6b302` today), then held until v0.4.2 is tagged (constraint 2,
`:515-516`; v0.4.2 is not tagged yet):
- T1, T2, T3, T4, T5, T7, T8, T9, T10, T11 and T14.

Waited for the F-23 plan's review, which passed in the re-review (its N2 is now applied); built now, and held the same way:
- T6, and after it T12 and T13, which carry its two commands and its row.

Waits for a signature:
- **T15 waits on draft D.** Its plan rests on ruling 18, which so far exists only in the ledger, so the plan's review of
  record follows D's signature (constraint 8, `:547-549`), and T15 is built after that review.
- **T16 waits on draft A.** No line of Mac work comes before A is signed (constraint 10). *(Changed 2026-12-02: it does not wait; see the second paragraph of this section.)*
- Neither signature holds anything else in the lane (`:1244`).

If a signature comes too late for v0.4.3's tag, its task rides a later release:
- **T15 rides v0.4.4** if draft D is signed and the T-04 plan reviewed before v0.4.4 tags, **and failing that
  v0.4.6.** Not v0.4.5: v0.4.6 does not wait for v0.4.5 and may tag before it (roadmap `:611`, "Not v0.4.5"). v0.4.6 needs
  draft D signed in any case (`:611`), and its design builds on T15's `CourseEntry.id` and its `set_fields` value
  check, `check_course_status` (`docs/specs/2026-12-01-new-semester-core-design.md`, worktree `v046-spec`, r2, D12, A1,
  A2 and A8).
  - In the release it rides, the tasks that are ordered after it wait for it: v0.4.4's T9a on `class.js` (v0.4.4's §6, wave 6)
    if it rides v0.4.4; v0.4.6's C14 on `surface.rs` and C15b on `class.js` (v0.4.6's §3.2) either way. If it rides
    v0.4.6, v0.4.4's T9a goes first and T15 rebases on it.
- **T16 rides the first release to tag after draft A is signed and the M-03 plan reviewed.** *(Changed 2026-12-02: the signature is no longer a condition; read it as the first release to tag after the M-03 plan is reviewed.)* It merges before v0.4.4's
  T10c, which builds on its job (v0.4.4's D10 and T10c). So if draft A comes after v0.4.4 tags, T16 goes first in the
  release that carries the Mac seams v0.4.4 holds back (v0.4.4's D12).

Reviewed (round 1, then the re-review, PASS):
- This note and the F-23 plan. The note's decisions rest on signed text, except D9 and D12, which only point to their
  plans.

## 5. The tests that prove each piece

Each test is written first and seen to fail. Everywhere: `cargo build --workspace` and `cargo test --workspace` pass
with 0 warnings (the `.rsrc` line is the only one accepted).

| Task | The tests |
|---|---|
| T1 | On view `all`, events on three later days give exactly those rows. On `today` there is no `calendar_events` key. A timed event with the exact span of a commitment that reaches into its day's window is left out; one whose commitment lies wholly outside the window stays. The payload size for a made-up busy calendar is reported. `surface_oracle.rs:38-40` and `build_state_never_writes` pass unchanged |
| T2 | With a staged fixture, a later day's event is drawn as unconfirmed, and one covered by a commitment occurrence with its title is not; today's drawing is unchanged |
| T3 | Worked example 1: E 80, P 100, R 100 makes the need 2*f* − 80, so A (93) needs 106 and is not listed; the four listed are A− 100.0, B+ 94.0, B 86.0, B− 80.0; `secured` is absent. Worked example 2, one missed item: 80 earned of 100 graded, a `NotSubmitted` item worth 20 due yesterday, and items worth 80 not yet due. Then P is 120, R is 80 and the need is 2.5*f* − 100: B+ needs 117.5 and is not listed; the four listed are B− 100.0, C+ 92.5, C 82.5, C− 75.0; `missed` is 1. (Counted as left, the item would make B+ read 94.0, the wrong number.) The same item due tomorrow is left, not missed. No `reach` on basis overall or none, or with nothing graded or nothing left. `secured` names the right letter. A category with no graded item has no percent; items with no category are left out; a missed item is in no category's average |
| T5 | A parsed feed writes start, an ok `lms` step and end under runner `ingest`. A failed fetch writes a WARN `lms` step and end, and still exits 1. The 404 "no LMS feed" answer, a missing address and an unreadable config write nothing. `ingest_main_journals_under_the_runners_via_and_run_id` (`ingest.rs:1921`) and the run-records oracle (`the_run_records_match_python_byte_for_byte`, `runs.rs:930-931`) pass unchanged. `source_reads` has a test per row of D4's table, including a coursework run that fails as a whole and a calendar feed with one skipped event, which still counts as read |
| T6 | In its plan |
| T7 | The zip holds the note folders and `profile/`. From a vault whose `ingest.yaml` carries an LMS address and a calendar address, the zip holds no `config/` or `state/` entry and neither address anywhere in its bytes. A `commitment-ask` and a `commitment-check` card in `approvals/` are not in the zip; every other approval is (Question 4). A second export the same day gets " (2)"; nothing is overwritten |
| T8 | A wizard-made vault keeps today's slots, with the order file and without it. A class created a day later takes the next slot and moves no other. Ending a class moves none in a vault of sixteen classes or fewer. In a vault of more than sixteen classes, both cases of the exception: ending the class that held a bumped class's slot gives the bumped class its own slot back; and with seventeen active classes, ending the fifth moves the seventeenth, which shared c1, to c5. In each case, "Make current" on the ended class restores every colour from before. `the_seventeenth_course_wraps_to_c1` passes unchanged. `rank` writes the file only when `courses/` holds a note, and every oracle test passes unchanged. `rank`'s time on a made-up 730-day journal is measured and reported |
| T9 | The carried tests, every frozen-reference test, and `judge`'s tier-1 tests pass |
| T10 | `scripts/ci/eol-check.ps1` passes; a fresh checkout shows no modified file |
| T11, T14 | `State`'s 7 days are unchanged. `closed_tasks` returns 120 days in the same row shape. "Show earlier" draws the older closes, and Undo works on them |
| T12 | Each command's envelope (`app/tests/commands.rs`); one `handler_lists.rs` test per command; `commands_split_by_shell_and_console` at 78 |
| T13 | `app/tests/ui_settings.rs` checks the read times on today's rows, one new row per configured source with no control on it, no row for a source the config does not name, the update-times row and its refusals, and Export's "Exported to" line |

## 6. The live proof (the main session, on staging, with a scratch profile and a scratch vault with grades, driven through the DOM)

**The vault.** A made-up source vault, with no real student's data, that carries grade notes, a task closed more than
seven days ago (its journal record dated then), and a calendar feed with events later in the week. The scratch copy is
made with `scripts\scratch-vault.ps1 -Source <that vault>`, which copies `state/` and so the old close
(`scripts/scratch-vault.ps1:10-13`).

1. **The class page:** grade rows, "Needed on the rest" on a class graded by points, and category averages.
2. **The Calendar:** an unconfirmed event on a later day this week.
3. **End a class, only if T15 ships in v0.4.3** (draft D signed, and its plan reviewed, before the tag): it shows under
   Not current and Undo brings it back; on disk the note has `status: archived` and the journal its record. If T15
   does not ship, the PR says so and this step is skipped here; it runs in the release that carries T15 (§4).
4. **The update times:** set one a few minutes ahead; the next slot runs then, and Settings, Status shows no "missing"
   row. A fourth time, or two an hour apart, is refused by name.
5. **Sources and Done:** after a slot each configured source has a read time; Tasks, Done, "Show earlier" lists the old
   close.
6. **Export:** the folder picker is a system window outside the DOM, and synthetic input is forbidden, so the proof
   stops at the picker. T7's and T12's tests prove what is written; the picker is Quinn's hand check.
7. **Afterwards** the scratch profile is removed. The PR says what was run and seen, and that M-03, M-04, H-19 and
   BR-03 change nothing a student sees.

## 7. What must not break

- **The references:** the three read-model references stay byte-identical, and the eight frozen references are
  untouched (`CLAUDE.md`'s rule 2; §5.9 `:1245`).
- **Nothing that reads writes:** `surface`, `closed_tasks` and `source_reads` never write.
- **Run records:** no existing record's bytes or keys change, and `ingest`'s journal records stay as they are.
- **`runners.yaml`:** every byte except the times line stays as it is, CRLF included. Without the marker,
  `expected_status` gives exactly today's rows.
- **Course notes:** "End this class" changes only the `status` line. A note with the wizard's `status: active` gets
  its bytes back on Undo; a note with no status line keeps an added `status: active`, which reads the same (T-04's plan).
- **The colours:** every vault made by the wizard keeps its current class colours.
- **The export:** no `config/` or `state/` file, and so no capability address, ever goes in the zip; nor does a local
  commitment card, unless Quinn rules otherwise (Question 4).
- **Exit codes:** `coursework`, `judge` and `sync` still always exit 0. `ingest` and `rank` exit as they do today.
- **No single-user assumption:** no school name in a step, a key or a row label, and the proof's vault data is made up.
- **Nothing shown as "coming"** (constraint 1): the new source rows carry no disabled control.

## 8. Not verified, and the check that settles each

1. Whether Blackboard lists a column that is not yet open as `NotSubmitted`, or leaves it out. If it is left out, D2's
   count is smaller, and the caption already says so. Check: the gradebook parser in `app/src/grades.rs`, on a class
   with future work.
2. **Settled (re-review N4): v0.4.2's branches.** Every v0.4.2 small fix is merged. origin/main is `64e6b302`
   (PRs #96, #97, #99 to #104 and #106 to #111, merged on 2026-12-01 and 12-02 UTC). v0.4.2 is not tagged yet, so
   constraint 2 still holds this lane's code. Against the files this note cites:
   - `fix/v042-null-body-400`, `fix/v042-tray-open-folder` and `fix/v042-site-faq-c28` (PRs #107 to #109) touch none.
   - `fix/v042-auth-503` and `fix/v042-billing-log-path` differed from main only in docs.
   - `fix/v042-judge-auth-outage` (PR #110) changes `engine/src/cloudmodel.rs` and one comment in
     `engine/src/enrich.rs`. This note cites neither.
   - `fix/v042-console-smalls-2` (PR #111, the console's 12-hour stamps) edits `pages/class.js` (its grade read-time
     helper) and `app/tests/ui_shell.rs`, where it adds tests and leaves the count at `:300`. T4 rebases on it (§3).
   - PRs #102 to #109 also reflow a line at `docs/reference/app.md:30-34` (T17 cites `:7-17`) and fix spacing in
     `app/Cargo.toml`.
   - Still to check at the tag, with `git diff --stat bf0e0ffb <v0.4.2 tag>`: anything merged after `64e6b302`.
3. **Settled (re-review N4):** `de975cfe` changes `engine/src/cloudmodel.rs` only, which this note does not cite.
4. What `rank`'s whole-journal read costs (T8 measures it) and what `calendar_events` weighs (T1 measures it).
5. That two desktops compute one class order: pulled journal records keep the `ts` the other desktop wrote
   (`engine/src/sync.rs:24-28`), so both should read the same first `create` date. Check: a `sync_replay`-style test
   in T8 that restores a vault and compares the order file.

Settled since r1 (review M1 and the fact-check):
- A line edit to `config/` with no journal record: `scaffold::restore_capability_url` is the precedent
  (`scaffold.rs:629-651`); `coursework.rs:1290-1298` is a line edit whose record is its card (§0).
- A failed `ingest` fetch exits 1 early (`ingest.rs:1246-1249`, `:1150-1159`), so D4 writes the step and `end_run` on
  every return after the run starts.
- The wizard checks slot times for control characters only (`scaffold.rs:484-489`), so D6's rules are new and apply
  only to a saved list.
- The `.gitattributes` lines change no byte: every tracked png, ttf and woff2 already reads as binary (D10).
- The slice 2 hunks are as D11 names them.

## Review r1: what was done

Findings from `docs/reports/2026-12-01-v043-review.md`:
- **I1** applied: D7 exports the note folders and `profile/` only; `config/` and `state/` stay out; T7 tests that no
  address reaches the zip; Question 4 covers the local cards.
- **I2** applied: F-23 is Contract with its own plan, `docs/plans/2026-12-01-v043-f23-update-times-plan.md`; r1's
  Question 1 is dropped; T6 waits for that plan's review.
- **I3** applied: D6 accepts one to three times at least three hours apart, refusing anything else by name; the limit
  is Question 3 because it is a cost and account-risk choice; the refusal tests are in the plan.
- **I4** applied: D8's order comes from `state/course-order.json`, written by `rank`, so the poll reads one small file;
  the clash exception and the no-free-slot wrap are stated in D8 and tested in T8.
- **I5** applied: the header, §3 and §4 are rebased on `bf0e0ffb`; T12 adds the `handler_lists.rs` tests and moves the
  `ui_shell.rs` count; T4, T11 and T14 no longer wait on a merge.
- **I6** applied: D2 counts past-due `NotSubmitted` work as 0 earned, never as left; T3 has the worked example.
- **M1** applied: §8 records the five answers; D4 writes the step and `end_run` on every return; T5 has a fetch-failure
  test.
- **M2** applied: D4's calendar row matches only `fetch failed` and `no ics_url`.
- **M3** applied in the T-04 plan: the stop condition covers the readers of `status`; ingest, grades, judge, the code
  table and the mail service are listed as unchanged by design.
- **M4** applied in the T-04 plan: test 2 uses a note with `status: active`; a note with no status line is covered.
- **M5** applied: T3, T8 and T11 are CR, as every `surface.rs` task is.
- **M6** applied: T15 names `console-ui` (Opus, high).
- **M7** applied: the page calls `pick_folder`, then `export_vault(dest)`.
- **M8** applied: §6 step 3 runs only if T15 ships; step 5's old close comes from a made-up source vault.
- **M9** not applied as worded: the M-03 plan keeps `macos-latest` and says why. The repository does not always pin:
  the Windows test job this one shadows runs on `windows-latest` (`ci.yml:75`); only `cloud-rls` and `site` pin
  `ubuntu-24.04`. The new pin test asserts `macos-latest`, so a change to it is deliberate.
- **M10** applied: D1's cost names the payload and `revision`; the T-04 plan cites draft D's path.

Fact-check, wrong:
- **W1** (stale base, `surface.rs` +77) applied: every citation is `bf0e0ffb`'s; D5 and D9 no longer wait on the Done fix.
- **W2** (v0.4.2 edits T12's and T13's files) applied: §3.
- **W3** (D4's no-feed skip) applied: D4 names which exits write and which do not.
- **W4** (the vault holds no secret) applied: D7.
- **W5** (T15's citation) applied: `:1231`.
- **W6** (who builds M-03) applied in the M-03 plan: draft A §5 and roadmap `:1240` give `contract-engineer` the test;
  the plan says the rest of the PR is its own choice, and why.
- **W7** (the precedent) applied: §0, fact 2.
- **W8** (Undo's bytes) applied: the T-04 plan and §7.
- **W9** (the v0.4.0 cut table) applied: the header lists the seven IDs it cut.

Fact-check, missing:
- **X1** (the `ui_shell.rs` pin) applied: T12.
- **X2** (the seventeenth-course test and the slot docs) applied: D8 keeps the test unchanged and names the doc comments
  and §3.17.
- **X3** (no rows for zyBooks, VHL and the feeds) applied: D4, "Where it shows", with the hand-over to v0.4.4.
- **X4** (the calendar rule) applied: D4's table.
- **X5** (the T-04 stop condition and the server reader) applied in the T-04 plan.
- **X6** (class notes with no `id:`) applied in the T-04 plan: the check goes by the note's real folder, not its id.
- **X7** (an atomic write and line endings for `runners.yaml`) applied: D6 and the F-23 plan.
- **X8** (D1's rule for later days) applied: D1 uses `the_day`'s rule day by day, and the page's own filter.
- **X9** (ruling 18's quote) applied in the T-04 plan: Quinn's words and the controller's record are labelled apart.
- **X10** (the wizard validates nothing) applied: D6 says how a vault with an odd time reads.

### Cross-document read

- **Two rows for zyBooks and VHL** (Important) applied: D4, "Where it shows", cites v0.4.4's D6.2, D1 and D1.1 by
  number; the old `:424-428` and `:430-440` are now v0.4.4's D5.1. T13 keys its rows by step name, which is v0.4.4's
  site `id`. The other half is v0.4.4's: its D6.2 and T9a have to say a site row replaces T13's row with the same `id`,
  with a page check that no site has two rows.
- **No release for a late signature** (Important) applied: §4 says T15 rides v0.4.4, failing that v0.4.6, and T16 the
  first release after draft A's signature, ahead of v0.4.4's T10c. §6 step 3 runs where T15 ships. Making v0.4.4's
  §4, wave 6, T10c and `class.js` order, and v0.4.6's A1, A2, C14 and C15b, follow that rule is theirs.
- **Draft A's C3 and F-23's edit** (Important) applied: D6 cites C3 and calls the in-place edit its exception. Draft A
  is the one to change: its C3 sentence covers every vault file, though a one-line edit in place is safer kept to the
  file's own ending. The F-23 plan is unchanged. The M-03 plan's quote of C3 still holds, because its three
  comparisons check whole-file writes. (Draft A has since changed C3; the re-review's N3, below, supersedes this.)
- **v0.4.4 reads r1** (Minor) applied: D4 no longer calls v0.4.4 unreviewed. The rest is v0.4.4's. For its open
  `lib.rs` question: this note's tasks add no `app/src/lib.rs` module (T12's files are `commands.rs`, `main.rs` and
  three tests), and T12 does name `ui_shell.rs`.

## Re-review: what was done

The re-review (`docs/reports/2026-12-01-v043-rereview.md`, PASS) closed every round-1 finding and found four minor
ones. Each was applied as worded. Beyond them, only three things changed: the status line at the top, the roles (the
2026-12-01 map: `implementer` at medium, `docs-keeper` at high), and the questions, which now come last.
- **N1** applied: D8's exception reads as worded. T8 tests both cases, and that "Make current" restores the colours
  from before.
- **N2** applied: D6's marker carries the time of the save and the list the file held before it (`at`, `was`), and
  `expected_status` drops a due time before `at` only when its `HH:MM` was not in `was`. The F-23 plan's change 3 and
  test 4 say the same; test 4 checks that a kept time's real miss still reads "missing".
- **N3** applied: D6 quotes draft A's C3 as it reads after draft A's re-review (`:125-127`; the amendment's (5),
  `:235-237`), says the edit falls under its in-place sentence, and drops the re-plan branch. The M-03 plan quotes the
  same words and re-cites draft A's §5 (`:174-178`, `macos-latest` at `:174`) and the `wincred` line (`:192-193`).
  The T-04 plan quotes draft D's D3 as it now reads (`:65-66`).
- **N4** applied: §8 items 2 and 3 are settled with the merged PRs (origin/main `64e6b302`); §3 has T4 rebase on
  `fix/v042-console-smalls-2` (PR #111); the header and §4 follow. v0.4.2 is not tagged, so constraint 2 still holds.
- **For Quinn:** the re-review's five decisions are Questions 1 to 5 below. Question 4 now carries the re-review's
  recommendation (leave the local cards out), and D7, T7 and §7 build it until Quinn rules, as D6 builds Question 3's.

For the sibling documents (none was edited here):
- Draft A's C3 now names notes, config files, journal or ledger lines, and generated JSON under `state/`. Two of the
  M-03 plan's comparisons check generated markdown under `state/` (`state/calendar.md`, `state/events.md`), which C3
  names in neither sentence; both are written through `pystr::write_text` (`engine/src/calfeed.rs:912`,
  `engine/src/eventroster.rs:243`), so they take the system's ending. Whether C3 should name them is draft A's.
- Line numbers others cite here: v0.4.4's `:123-164` and `:149-154` (D4) still hold; T12's row is now `:353` (v0.4.4
  cites `:336`); the status line is now `:3` (v0.4.6 cites `:8`).

## Questions that are Quinn's

Questions 1 to 4 keep their numbers (the F-23 plan cites 2 and 3). Question 5 comes from the re-review.

1. **"Needed on the rest": up to four target letters, or only the next one up?** The mockup lists up to four, highest
   first (`class.js:669-723` in the design folder); the research suggested the next letter up.
   - **Recommendation:** up to four, as D2 builds. *Why:* the list stops at a need of 100, so it never shows a letter
     out of reach, and a student weighing an A against a B needs both.
   - Quinn, 2026-12-02: "Up to four (Recommended)"
2. **When a new update time has already passed today, should Knowlu update at once?**
   - **Recommendation:** yes, as D6 says. *Why:* the scheduler already runs a slot it still owes
     (`engine/src/schedule.rs:40-56`), so it needs no code, and the student gets a fresh plan straight away.
   - Quinn, 2026-12-02: "Yes (Recommended)"
3. **How many update times may a student set, and how far apart?** Each one is a cloud judgment and a sign-in to every
   school site. The wizard sets two and the mockup shows three. Close times a wizard already wrote stay accepted
   (`scaffold.rs:484-489`).
   - **Recommendation:** one to three, at least three hours apart counting across midnight, as the F-23 plan builds.
     *Why:* three covers morning, midday and evening, and more would add model cost and the risk of a locked school
     account for little gain.
   - Quinn, 2026-12-02: "One to three, 3+ hours apart (Recommended)"
4. **Should Export include the calendar-question cards (`commitment-ask`, `commitment-check`)?** They sit in
   `approvals/` and hold only what Knowlu guessed from the student's calendar and the student has not decided. r2 put
   them in; the re-review recommends leaving them out, and D7 now builds that.
   - **Recommendation:** leave them out. *Why:* `CLAUDE.md` says these cards never leave the device, with no scope
     limited to sync, and what the student confirmed or declined is in `commitments/`, which the export carries.
   - Quinn, 2026-12-02: "Leave them out (Recommended)"
5. **"End this class": what happens to the class's open tasks?** This is the T-04 plan's Question 1, which keeps that
   number there because draft D and v0.4.6's design cite it. Draft D's D3 reads "From v0.4.6 on, an ended class's
   leftover tasks are offered on a review card, however the class was ended"
   (`docs/specs/2026-12-01-amendment-draft-d-new-semester.md:65-66`, worktree `draft-d`, unsigned).
   - **Recommendation:** they stay on the list, and the confirm says how many. *Why:* Knowlu changes nothing the
     student has not confirmed, and the core's leftover card (T-08) offers them from v0.4.6.
   - Quinn, 2026-12-02: "Yes, they stay (Recommended)"
