# v0.4.8: the Calendar — add your own things, fix a class's time

**Status:** reviewed twice, and round 2's fixes are applied (2026-12-02). The reviews are
`docs/reports/2026-12-02-v048-calendar-own-things-spec-review.md` (round 1) and
`docs/reports/2026-12-02-v048-calendar-own-things-spec-rereview.md` (round 2). Nothing is built. Two product questions
and one rule yes/no for Quinn, in §12.

**Changed 2026-12-02, later the same day; this paragraph governs where the text below differs.** Quinn answered all three questions of §12, each recorded under its question: Q1 "Yes (Recommended)", Q2 "Yes (Recommended)", and Q3 (the CLAUDE.md line, approved with two others as "commitments names --add, --skip"). So the Q2-conditional text ("only if Q2 is yes": the `at` form, E-3 and U-1's build of it, test 16, live-proof step 6) now holds, and the Q3 fallback of §4 does not apply. The CLAUDE.md edit (the main session's, in the lane PR that needs it) and the A19 line (D-2's) are not yet made. Quinn also answered whether any build waits for Draft A or Draft C to be signed (§9, "What waits for Quinn"): none does.

**Size: Contract** (roadmap §4, `docs/plans/2026-11-21-v04x-to-v050-roadmap.md:613`; §5.14, `:1410-1435`). Three things
make it Contract:
- a decline marker for one meeting syncs, and its key is a new namespace beside today's series keys;
- a note write is carried from a branch (F-04);
- a calendar address is saved to the account (D12, Quinn's ruling of 2026-12-02).

No `cloud/` change, no migration and no money step. Nothing touches production except the live proof, which runs on
staging.

**A plan follows before any task.** As Contract work, this spec is followed by a plan in `docs/plans/` with a fidelity
ledger (CLAUDE.md, "Workflow"; roadmap §5.14, "A spec … and a plan", `:1427`). The ledger maps every decision (D1-D12),
every exit in §4 and every item in §6 to a task and a test. §9 is that plan's outline, not the dispatch list.

**What it builds:**
- F-04: change a class's days, times or room in its Details. Carried from `feat/o3-long-onboarding`, plus the room.
- F-03: add a commitment of your own (a shift, a club, a one-time thing), from the Calendar.
- "No" to one meeting of a commitment, and (if Quinn agrees, Q2) to one event from your own calendar.
- Remove a commitment you added.
- H-24's two week-calendar gaps: an overnight commitment, and `free_blocks` with an inverted class.
- A personal calendar link after setup (D12). Quinn placed it here on 2026-12-02
  (`docs/specs/2026-12-01-new-semester-core-design.md:1220-1230`).

**Authority.** The cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`) wins where documents disagree. Then:
- `VISION.md`: commitments are typed (`:36-39`); a change the student starts acts at once, with undo (`:40-51`);
  Knowlu never edits the student's other calendars (`:141-146`).
- The roadmap §5.14, and its §3 constraints 1, 6, 9 and 12 (`:510-576`).
- The commitment model, phase 2 (`docs/specs/2026-09-24-commitment-model-phase2-design.md`), D4, D5 and D8 (`:52-84`).
- The deadline-ordering spec, §2.3 (`docs/specs/2026-10-24-deadline-ordering-formula.md:161-174`) and §12 (`:653-656`).
- The sources-in-the-console spec, D4.6 (`docs/specs/2026-12-01-sources-in-the-console-design.md:433-447`).
- The Calendar write-path brief, the salvage map and the Calendar's design brief. All three are private papers and are
  not cited by path.

**Citations.** Every `path:line` is in this worktree (`v048-spec`, cut from origin/main), except the branch code, which
was read in the on-disk worktree `.claude/worktrees/o3-long-onboarding`. The round-1 review checked those branch
citations against `origin/feat/o3-long-onboarding` (`5ad4319f`) with `git show`, and they match.

**Quinn's steer of 2026-12-02 applies.** Nothing waits on accounts. No terms, privacy or wording edits; what this
release makes stale is listed once, in §11. Small details are decided here and say so.

## 1. What a student gets

On the Calendar:

1. **Add.** A quiet Add control, or a press on open time, opens a short form in the side panel: name, kind, level,
   days, start, end, room, and "every week" or "once". Saving writes a confirmed commitment at once. The block appears,
   and Home's free time and plan shrink to fit. Undo takes it back.
2. **A night shift works.** An end before the start is offered as "ends the next day". The shift is busy on both sides
   of midnight. Today that evening reads as free (H-24).
3. **Fix a class.** In a class's Details, its days, start, end and room can be changed. The change holds: a later
   calendar change to that field is not offered again (subject to Q1).
4. **No to one meeting.** "No" on one meeting of any commitment (class cancelled, shift swapped) frees that time on
   that date only. Every other week is unchanged. Undo takes it back.
5. **No to an event you never added** (only if Q2 is yes). An event from your own calendar that no commitment covers
   gets Add, which opens the form filled in as a one-time thing, and No, which frees the time. Today the Calendar draws
   such an event, on today only, as a soft block marked "from your calendar" (`app/static/js/pages/calendar.js:216-217`,
   `:263`). The Calendar's design brief (a private paper) draws it as a dashed "is this yours?" block.
6. **Remove** a commitment you added yourself. It waits behind a 10-second Undo, as "Remove from My day" does today.
7. **Every commitment change syncs.** A second computer on the same account sees the new commitment, the changed room
   and the skipped meeting. Nothing becomes a proposal card. The calendar link of item 8 does not sync (D12).

In Settings → Sources:

8. **Link your own calendar after setup** (D12). Paste the calendar's secret address. Knowlu checks it, saves it to the
   account, and the next run reads it.

Underneath, without a control: a hand-edited `week_template.yaml` with a class whose end is before its start no
longer counts the time before that class twice (H-24).

## 2. Decisions

### D1. F-04 is carried as it is, and the room joins it

**Decided.** Carry the branch's two halves unchanged, then add `where` beside `meets` in the same way.

What the branch has (checked against origin in round 1). Each half is three commits
(`git log 3de33f9c^..88f36279` on origin), and all six are carried:
- Engine: `3de33f9c` (test 45, red), `47a6df88` (`check_console_edit`'s `meets` branch) and `d14e0fcb` (review
  fixes: it drops a dead empty-days check, adds the repeated-day comment at branch `:4140-4141`, and adds the exact
  full-line assertion at branch `:11794-11798` quoted below). `d14e0fcb` also adds a review report under
  `docs/reports/`; that stays with the branch's record and is not carried here.
- App: `6a0a2eae` (test 46), `2c0875a9` (`EDITABLE` and `set_fields_inner`) and `88f36279` (a doc-comment fix, plus a
  review report that also stays with the record).

What the code does:
- Engine. `CONSOLE_FIELDS` becomes `["kind", "level", "meets"]` (branch `engine/src/commitments.rs:4104`; on main it is
  `["kind", "level"]`, `:3646`). `check_console_edit` gains a `meets` branch: the value must be a non-empty list that
  `answer_literal` accepts, with no day repeated in an entry. Every refusal answers one fixed line, "A class time needs
  at least one day, and a start before its end." (branch `:4131-4150`).
- Test 45 is the engine test, `a_meets_edit_passes_only_as_a_valid_list_on_a_confirmed_class` (branch
  `:11766-11829`). It pins the written line,
  `[{days: [wed, mon], end: '10:15', start: '09:00'}, {days: [fri], end: '16:00', start: '15:00'}]`, and eleven
  refusals, `15:00`–`14:00` among them.
- App. `EDITABLE` gains `meets` (branch `app/src/commands.rs:151`; main has 14 names, `:149`). `set_fields_inner`
  builds the `meets` literal with `answer_literal`, not `literal_for` (branch `:229`).
- Test 46 is the only app test. It is two functions in `app/tests/commands.rs`:
  `set_fields_writes_one_canonical_meets_line_as_the_student` (a `meets` set writes one `meets:` line, journal first,
  as the student) and `set_fields_refuses_a_bad_or_misplaced_meets_and_writes_nothing` (a refused value changes no
  byte). It asserts `EDITABLE.len() == 15`. The branch plan lists both tests (its long-onboarding plan, `:6112-6118`).

What this release adds:
- `where` joins `CONSOLE_FIELDS` and `EDITABLE`. The engine accepts a string that is one line and 1 to 80 characters
  after trimming, the bound `create_confirmed` already applies (`WHERE_MAX`, `commitments.rs:1386`). It refuses longer
  text by name and does not cut it, because the student typed it. Null or an empty string clears the room and writes
  `where: null`.
- The literal comes from one new engine function, beside `answer_literal`. `set_fields_inner` calls it for `where`,
  the way the branch calls `answer_literal` for `meets`. `where` does not join `QUOTED`, because `literal_for` refuses a
  null in a `QUOTED` field (`app/src/commands.rs:205-211`).
- With `where`, `EDITABLE` has 16 names, so test 46's count assertion moves from 15 to 16. That one line is the only
  change to a carried test, and its reason is `where`.
- Overnight times are not accepted through this edit. The carried test refuses `15:00`–`14:00`, and that stays. An
  overnight commitment is edited as its two parts (D6).

**Why.**
- The roadmap says of F-04, "It is not built a second time." (`:1417`), and the branch is tested.
- The room is the "room" in the roadmap's own name for F-04 ("Change a class's time, days or room", `:1415`). It is a
  plain string with a known bound. Today it is changed by nothing but the calendar, the registrar and a hand edit.
- The judge-once rule already makes a student's edit hold, for both fields. `detect_changes` never proposes back a
  field the journal shows the student set by hand (`commitments.rs:4014-4020`). The registrar files a
  `commitment-check` card for such a field instead of writing it (CLAUDE.md, "Command and app contracts").

**A19 is re-signed, not rewritten.** The branch's A19 reads: "the console may set a confirmed commitment's `meets` as
well as `kind` and `level`… Signed by Quinn, 2026-10-24". The branch never merged, so main's phase-2 spec still says
only `kind` and `level` (D5, `docs/specs/2026-09-24-commitment-model-phase2-design.md:66-70`). Q1 asks Quinn to
confirm it, with `where` added. The dated line in the phase-2 spec is written after the answer (task D-1).

**Recommend:** carry it, add `where`, and ask Q1.

### D2. The student's class time beats the calendar's own instances

**The trap.** For a note keyed `gcal-series:` or `ics-series:`, the week calendar uses the series' actual instances
inside the 28-day horizon, not the note's `meets` (`weekcal.rs:307-334`; `commitment_busy_on`,
`commitments.rs:8531-8558`). So a student who moves a class to 10:00 would see the Calendar page draw it at 10:00,
because the page draws by `meets` (`app/static/js/pages/calendar_data.js:50-80`). But free time and the plan would
keep the old hour for four weeks. The branch does not address this.

**Decided.** A note whose `meets` the journal shows the student set (`journal.human_edited(note_id, "meets")`, the
test `is_human_set` uses, `commitments.rs:3784-3786`) loses its horizon entry. Its weekly `meets` rule then applies
everywhere.
- One engine function decides this: it takes the loaded commitments, the series' instances map and the events, and
  returns the map with those keys removed and the events less the ones the next point drops.
- **The calendar's own events at the old hour go too.** The student's Google or ICS calendar did not move, so
  `state/calendar.md` still holds the class at its old hour. `free_blocks` and `free_blocks_to_midnight` subtract every
  timed event (`weekcal.rs:405-414`, `:438-440`), and `the_day` draws an event as its own `busy` block unless its span
  equals a commitment's (`surface.rs:1244`). The Calendar then draws that block as an event no commitment covers
  (`calendar_data.js:84-94`). So when the function removes a note's horizon entry, it also drops each timed event
  whose date and exact span equal one of that source's instances. This is D5's twin rule, applied here.
- `WeekCalendar::for_vault_with_warnings` (`weekcal.rs:192-203`) calls it before `from_file` and `with_instances`,
  so the filtered events and the filtered map go in together.
- Every caller of `commitment_busy_on` and `conflicts` passes the same filtered map, so the two can never disagree.
  The test at `commitments.rs:8977-9023` pins that today. Today the only production caller of `instances_map` is
  `weekcal.rs:201`, and `conflicts` is called only by tests.
- It opens a journal only when some confirmed note's `source_uid` has a horizon entry. A vault with no calendar series
  reads no journal here.
- An agent's `set` of `meets` does not count. `human_edited` counts only a later `set` by a human, never the `create`
  (`commitments.rs:3778-3783`).

**Why.** It is the same rule judge-once already applies to the note: the student's value wins over the calendar's.
Registrar notes are unaffected, because the registrar source has no instances (`commitments.rs:1516-1521`). `where`
has no instances, so it needs nothing here.

**Cost.** The page builds state every 60 seconds and on each write (`app/tests/ui_shell.rs:495`). When a series-backed
note exists, each build reads the journal once more. The size of that read is `unverified`; task E-4a measures it on a
vault with a semester of journal. If it matters, the build passes its own journal in (`surface.rs:2492` already opens
one).

**Known edge.** Undoing a time edit is a second `set` by the student, so the note keeps its weekly rule afterwards. A
class the calendar cancels on one date is then still busy that day, and the student can say No to that meeting (D5).

**Recommend:** as decided.

### D3. F-03: `commitments --add`, an engine mode that writes one confirmed note as the student

**Decided.** A new mode of the `commitments` command: `knowlu-engine commitments --vault <v> [--today D] --add <file>
[--via dashboard]`. It conflicts with `--confirm`, `--registrar`, `--skip` (D5) and `--actor`.
- It reads one JSON object from the file (§4 gives the shape).
- It validates every field before any write. Bad input exits 2 and writes nothing.
- It writes one note through `write::create`, journal first, by reusing `create_confirmed_as`
  (`commitments.rs:4449-4514`) with an empty key.
- It prints `{"created": "<rel path>", "id": "cmt_…"}` through `ledger::dumps_value` and exits 0.
- The actor is always the vault's human token from `config/actor.yaml`, resolved the way `--confirm` resolves it
  with no flag (`human_or_vaults`, `engine/src/main.rs:540`). A bad token is the existing named error, before any
  write.
- It takes no `--actor`. `human_or_vaults` passes any `--actor` value through unchanged (`main.rs:710-718`), so
  `--add --actor agent:x` would write a note with no key as an agent. `journal.human_set` would then find no human
  `create`, and judge-once would not freeze it. `clap` refuses `--actor` beside `--add` or `--skip` at exit 2, before
  any read. The app passes no `--actor` anyway (`app/src/week.rs:17-26`). Decided here.

**The body needs one new branch.** `create_confirmed_as` picks the body from the key. For an empty key outside the
planning day it would fall through to "Found as a weekly series on your calendar." (`:4501-4503`), which is false for
a note the student made. Today no caller passes an empty key outside the planning day: both callers that do are
planning-day paths (`:4813`, `:5181`). So an empty key, tested first in the non-planning branch, writes "You added this
yourself." (wording decided here). The `kind: event` body stays as it is for keyed notes (`:4490-4494`).

**Strict where today's card path is lenient.** `proposed` (`:4397-4429`) cuts a long title and turns an unknown level
into the kind's default. `--add` refuses both instead:
- `kind` must be in `CONSOLE_KINDS`, the nine kinds without `planning-day` (`commitments.rs:3650-3651`).
- `level` must be `hard`, `soft` or `optional`. If absent, it is the kind's default (`default_level`, `:64-71`).
- `title` must be one line, 1 to 200 characters.
- `meets` must be non-empty, each entry valid under D6.
- `where` must be one line, 1 to 80 characters, or absent.
- `from` and `until` must be dates, with `from` on or before `until`.
- `course` must be absent or the slug of a note in `courses/`.

**Why an engine command, not a `set_fields` cousin.** The roadmap names it so (`:1418`). `commands.rs` computes
nothing, and the exit-2 rule is the same contract `--confirm` keeps (`main.rs:77-85`).

**Why a child process, as `--confirm` is.** The app runs `--confirm` as a child under `vault_io` and the sync run lock,
because it writes in `commitments/`, a synced folder, and the slot's `sync` step is a child that takes only that lock
(`app/src/week.rs:100-118`). `--add` writes there too, so it gets the same hold.

**What it does not do.** It writes no `source_uid` (`:4504-4506` already omits an empty key). So no agent watches the
note, and judge-once freezes every field: `journal.human_set` counts the student's `create`. A note made this way
closes a matching series proposal the way a hand-written note with no key already does (`approvals.rs:5772`).

**Recommend:** as decided.

### D4. Remove is only for a commitment with no key

**Decided.** The page offers Remove only on a confirmed commitment whose `source_uid` is null. Every row of
`your_week` already carries `source_uid` (`commitments.rs:5278`). Remove uses the existing `delete_note`, which
archives through `write::delete` (`app/src/commands.rs:333-335`).

`delete_note` checks no folder today, so the page alone would be the guard. That is not enough, because a keyed note
that is archived would be proposed again on the next run: its key is no longer answered (`commitments.rs:2672-2678`).
So `delete_note_inner` first calls a new read-only engine check. For a path under `commitments/`, the check allows only:
- a confirmed note with no `source_uid`;
- a decline marker whose key starts `one:`. This is how Undo of a "No" works (D9).

It refuses everything else under `commitments/` by name: a keyed note, a series or card marker, the planning day.
Paths outside `commitments/` pass unchanged.

**The sync run lock.** Remove, Undo of Add and Undo of No all delete a note in `commitments/`, the synced folder that
D3 holds the lock for. So when the note is under `commitments/`, `delete_note_inner` also takes the sync run lock with
`hold_sync_lock` (`app/src/week.rs:122`), inside `mutate` after its `vault_io` (`commands.rs:193`), so `vault_io`
still comes first as in `run_confirm` (`week.rs:115-116`). The lock is taken without waiting. If a sync holds it, the
delete answers the existing `SYNC_RUNNING` line (`week.rs:101`, private to `week.rs` today, so A-2 makes it
`pub(crate)`) and moves nothing. Decided here; a path outside
`commitments/` takes no extra lock.

**Why.** Phase-2 D8 still holds for keyed notes: removing one "would need a decline path for a confirmed note's key"
(`docs/specs/2026-09-24-commitment-model-phase2-design.md:80-84`), and nothing asks for it here. Setting such a note to
optional already frees its time.

**Recommend:** as decided. Removing a commitment Knowlu found goes on the later list (D11).

### D5. "No" to one meeting: the `one:` key namespace (the Contract trigger)

**The key.** One new prefix, `one:`, never used before (no `one:` key exists in `engine/src`). It has two forms:
- **One meeting of a confirmed commitment:** `one:<note id>:<YYYY-MM-DD>`, for example
  `one:cmt_5d2e8a1f90:2026-12-09`. The note id is the opaque `id:` every note has (`ids.rs:26-31`). It is the same on
  every computer, because the note syncs. It works for every source: a calendar series, the registrar, a card, or a
  note the student made.
- **One event from the student's own calendar that no commitment covers** (only if Q2 is yes):
  `one:at:<YYYY-MM-DD>T<HH:MM>-<HH:MM>`, for example `one:at:2026-12-09T18:00-20:00`. It holds the event's start date,
  start time and end time, and nothing else. An event crossing midnight keeps its start date and wall-clock end
  (`one:at:2026-12-09T23:00-01:00`). The two forms cannot collide: a note id is `cmt_` and ten hex digits.

**Why the date and times, and not the title.** The calendar snapshot keeps no event id: a line is
`- {feed} · {span} · {title}` (`calfeed.rs:51-71`). Its format is frozen by `calendar-snapshot-gcal.md`, so no id can
be added. The date and times are enough to find the event again, so data minimisation (`VISION.md:188`) says to
stop there. A title, even hashed, would put a copy of what the event is into the synced vault, and a short title can be
guessed from its hash. The time alone says only that the student had something then and said No.
- The cost: two different events with exactly the same start and end on that date are both freed. That is the same
  equality rule `the_day` uses to draw an event and a commitment once (`surface.rs:1244`).

**The marker.** The bytes are those of every decline marker today: `create_marker_as` (`commitments.rs:4338-4357`)
writes `id`, `type: commitment`, `status: declined`, `source_uid`, and nothing else. The file is
`commitments/declined-<first 10 hex of sha256(key)>.md` (`marker_stem`, `:4301-4305`). §3 gives the bytes.

**What `sync` sends, and what the server needs.**
- `sync` sends the marker note and its `create` record, like every marker. A marker is not a local card:
  `local_card_note` matches any note whose frontmatter `kind` is in `LOCAL_CARD_KINDS`, or whose `created_by` is the
  sync `ACTOR` (`sync.rs:521-533`; it does not check `type: approval`). A marker has neither field, and a test already
  pins that a marker returns `None` (`sync.rs:2730-2734`). A note `--add` writes has neither either.
- The server's note-path rule is path-only: `NOTE_PATH_RE` (`cloud/supabase/functions/_shared/sync_rows.ts:29`) and the
  check in the latest `sync_note_path_check` migration
  (`cloud/supabase/migrations/20260929000100_sync_note_path_check_grades.sql:28`). The path is the same shape as
  today's markers, and the key travels inside the body. So the server needs no change, and the two tripwires
  (`commitments.rs:6103-6111`, `:6113-6135`) pass as they are.
- The new test is one more case in `sync.rs`'s own test: both `one:` forms return `None` (task C-1). `sync.rs` is on
  the contract list, so `contract-engineer` writes it.

**Nothing existing reads it as a series answer.** Every reader of `Commitments.declined` asks whether a series, card
or window key is in it (`commitments.rs:2677`, `:2744`, `:3507`, `:3638`, `:4051`, `:4933`, `:4960`, `:5125`, `:5146`).
A `one:` key equals none of those, so proposals, cards and change detection are unchanged. An older app on another
computer loads the marker as one more declined key that matches nothing. There, that meeting stays busy until it
updates.

**The effect,** applied in one place, `WeekCalendar::for_vault_with_warnings`, which already loads the commitments
(`weekcal.rs:193`). Every reader built on it sees the same thing: `rank`'s calendar (`cli.rs:632`), the read model
(`surface.rs:244`), and v0.4.3's `calendar_events` once it reads `l.cal`.
- `CommitmentSpan` gains the note's `id` (`weekcal.rs:28-37` has none; `Commitments::spans` fills it,
  `commitments.rs:111-133`).
- `active_spans` (`weekcal.rs:307-334`) emits nothing on that date for a skipped note id, on both the weekly path and
  the instances path. So `spans_on`, `template_blocks`, `free_blocks` and `free_blocks_to_midnight` all agree.
- The calendar's own copy of that meeting goes too. A timed event with exactly the span the note would have been busy
  on that date (`commitment_busy_on`'s answer, before the skip) is dropped from the events. Without this, a Google class
  would stay busy through its own event, because `free_blocks` subtracts every timed event (`weekcal.rs:405-414`).
- For a note whose time the student edited (D2), the twin is the event at that date's instance span, not at `meets`.
  D2's own drop already removes that event, so the No frees the student's `meets` time on that date.
- For the `one:at:` form, the matching timed event is dropped.
- `commitment_busy_on` returns nothing for a skipped `(id, date)`, so `conflicts` agrees.

**The command.** `commitments --skip <file>` writes the marker as the student, through `create_marker_as` with the
console's context. Input and exits are in §4. The checks run in this order:
1. The input is readable and has exactly one form. For the note form, `note` is an id `ids::is_id` accepts
   (`ids.rs:29-31`); `load` itself accepts any `id:` text, so the input check is the guard. Every date and time is
   parsed strictly: a date is `YYYY-MM-DD` and a time is zero-padded `HH:MM`. Anything else is refused at exit 2. The
   key is formatted from the parsed values, never copied from the input text, so one meeting or event has one key.
2. **The key is already in `declined`.** Then it prints `declined: null` and exits 0, writing nothing, whatever the
   checks below would say. A second No, from a stale page or after another computer synced the marker, is a no-op.
   This matches `create_marker_as`, which returns `Ok(None)` for a declined key (`:4344-4346`).
3. Only then, for the note form: the note is a confirmed, non-planning-day commitment; the date is today or later; and
   the note meets on that date under D2's rule. The meeting check uses the skip-blind answer, `commitment_busy_on`
   before the skip, the same answer the twin uses. Level is not consulted, so an optional note's meeting can be skipped
   too.
4. For `one:at:`: a timed event with that exact span is in `state/calendar.md` on that date.

No twin markers: one meeting has one key.

**The page needs the dates.** `your_week`'s rows gain `skipped`: the dates, today or later and sorted, of every
`one:<that id>:` marker. The page's `expand` skips those dates. `your_week` is not the read model (§5).

**Recommend:** as decided. Q2 asks only whether the `one:at:` form ships.

### D6. Overnight: split at the write, never stored inverted (H-24 gap A)

**Today.** A commitment cannot cross midnight. `parse_entry` refuses an entry whose end is not after its start
(`commitments.rs:204`). A note with no valid entry is ignored with a warning (`:329-337`). `weekly_span_block` and
`active_spans` drop inverted spans as a second guard (`weekcal.rs:272-275`, `:323`). So a night shift, if anyone could
write one, would read as a free evening (deadline spec §2.3, `:165-168`).

**Decided.** `--add` accepts an entry with `"overnight": true` and its end before its start. It writes that entry as two
valid entries: the start time to `23:59` on the chosen days, and `00:00` to the end time on each following day. One
engine function does the split. §3 shows the bytes.
- An end before the start without `overnight` is refused at exit 2.
- `overnight` with an end after the start is refused too.
- So a typo never becomes a 20-hour shift. The page shows "ends the next day" and sets the flag only when the student
  sees it.
- A one-time overnight thing writes `until` as the next date, so its after-midnight part counts. A weekly one keeps the
  `until` the student gave, so the hours after midnight following the last night are not busy. That is a known limit,
  left as it is.

**Why.**
- `meets` keeps its meaning. Every engine, this one and an older one on another computer, reads the note the same way.
- `parse_entry`, `weekcal`, `commitment_busy_on` and the page's `expand` (which skips `e <= s`,
  `calendar_data.js:50-80`) all stay as they are.
- `23:59` is the existing precedent: an accepted campus event past midnight books to `23:59` (`eventaccept.rs:202-208`).
  The one free minute left before midnight is under every `min_block_minutes`, so it never shows.

**What stays.** A hand-written inverted entry is still skipped with its named warning (`commitments.rs:329-331`). The
test `commitments_at_midnight` (`weekcal.rs:1423-1443`) is unchanged.

**Known limit.** Details shows an overnight commitment as its two parts, and edits each part through D1. Joining them
in Details is on the later list (D11).

**Known limit: "No" to one night frees the wrong half.** A No skips the note's meetings on one date (D5), and the two
parts of a night fall on two dates. With Fri and Sat nights stored as `fri,sat 22:00–23:59` plus `sat,sun
00:00–02:00`, No to Friday frees Fri 22:00–23:59 but leaves Sat 00:00–02:00 busy. No to Saturday frees Sat 00:00–02:00,
which is Friday's shift, along with Saturday's start. The plan rarely notices, because the window starts in the
morning, but the Calendar draws it wrongly. Left as it is, decided here; a No that frees one whole night is on the
later list (D11).

**Recommend:** as decided. It is low-stakes and decided here.

### D7. An inverted template class is dropped before the walk (H-24 gap B)

**Today.** `class_busy` (`weekcal.rs:253-265`) passes a `week_template.yaml` class through unchecked. In the cursor walk
(`walk_busy`, `:356-377`) an inverted class cuts a free block at its start without moving the cursor past it. So
`free_blocks` counts the time before it twice (deadline spec §2.3, `:169-174`).
`free_blocks_to_midnight` already drops such spans (`:436`).

**Decided.** `class_busy` drops a class whose end is not after its start. That one change covers `template_blocks`,
`template_only_blocks`, `free_blocks`, `capacity` and `the_day`'s class gaps. The doc line saying `free_blocks` "keeps
today's behaviour for an inverted class" (`:425`) is corrected.

**Why it moves no reference.** The three fixture templates have no inverted class
(`engine/tests/fixtures/{vault-s1,vault-s1-migrated,vault-full}/config/week_template.yaml`; Tue 17:00–18:15 runs past
`day_end` but is not inverted). The app's scaffold template has no classes (`app/assets/scaffold/week_template.yaml`).
So only a hand-edited template is affected.

**Recommend:** as decided.

### D8. What the Calendar offers, and what the app passes through

The Calendar is read-only today. Its one write is the Due lane's check (`app/static/js/pages/calendar.js:1-3`).
Pressing a block opens Details in the side panel, as kind `cal-thing` (`:378-385`, `:409-410`). This release adds the
following. The layout and words are `console-ui`'s, within the Calendar's design brief (a private paper).

| Where | Control | Command | Engine |
|---|---|---|---|
| Top row, and a press on open time (prefilled with that day and hour); key `A` | Add, a form in the side panel | `commitment_add` (new) | `commitments --add` (D3) |
| Details of any commitment | Edit days, start, end, room; also name, kind, level | `set_fields` (existing) | `check_console_edit`, `meets` from the branch, `where` new (D1) |
| Details of one meeting (the block pressed carries its date) | No | `commitment_skip` (new) | `commitments --skip` (D5) |
| Details of a commitment with no key | Remove | `delete_note` (existing), after 10 s | the new delete check (D4) |
| An event no commitment covers: today, a soft block marked "from your calendar" on today only (`calendar.js:216-217`, `:263`; Details reads "From your calendar", `:374`); in the design brief, a dashed "is this yours?" block; later days once v0.4.3's `calendar_events` lands | Add (the form, filled in, "once") | `commitment_add` | `--add` |
| The same block (only if Q2 is yes) | No | `commitment_skip` with `at` | `--skip` |

- "Once" writes `days` = that date's weekday, and `from` = `until` = that date. That is the shape an accepted campus
  event already has (`eventaccept.rs:215-225`).
- "Every week" writes the chosen days, `from` = the first date (default today), and `until` only if the student sets
  one.
- Kind words: the page's `KIND_WORD` (`calendar.js:30`) gains any of the nine `CONSOLE_KINDS` it lacks.

**The app layer computes nothing.**
- `commitment_add(view, input)` and `commitment_skip(view, input)` go in `app/src/week.rs`, beside
  `commitments_confirm`. Each writes its input to the profile's `tmp\` folder, runs the engine child under `vault_io`
  and the sync run lock, deletes the file, and returns `{ok, error, result, state}` for `view`. That is
  `commitments_confirm_inner`'s path (`week.rs:73-118`), with the flag and argv changed. A sync that holds the lock
  gets the existing "a sync is running; try again in a moment" (`:101`), and nothing runs.
- Both take `view`, so both join `VIEWED` in `app/static/js/data.js:30`. Pin 11 reads the list from `app/src` and
  fails if they don't (`app/tests/ui_shell.rs:237-245`).
- Both go in `run_console`'s `generate_handler!` list (`app/src/main.rs:270`), not the setup list (`:181`).
- `set_fields_inner` gains the two literal routes (D1). `delete_note_inner` gains the delete check (D4). Nothing else in
  `commands.rs` changes.
- The console's command count moves by three: these two, and D12's. Main pins 73 (`app/tests/ui_shell.rs:300`), and
  v0.4.3 to v0.4.7 move it first, so the task recounts at merge and writes the number with its reason.
  `app/tests/handler_lists.rs` names the new ones.

**Why these controls and no more.** They are the roadmap's v0.4.8 pieces (`:1410-1435`). They also include the Add and
No that the Calendar's design brief (a private paper) asks of the unanswered item (its decision 14, `unverified`, §10
item 11). Moving and resizing blocks are v0.4.9's (`:614`).

**Recommend:** as decided.

### D9. Undo: write at once, take it back through the engine

"The student asked… It acts at once, with undo" (`VISION.md:44`).

| Action | Written | Undo |
|---|---|---|
| Add | at once | `delete_note` on the returned `id`; D4's check allows a note with no key |
| No | at once | `delete_note` on the returned marker `id`; D4's check allows a `one:` marker |
| Edit time, room, name, kind or level | at once | `set_fields` with the value the page held before |
| Remove | after 10 seconds | before the write, nothing to reverse. This is `removeFromMyDay`'s pattern (`app/static/js/pages/home_aside.js:256-293`), because nothing restores an archived note |

- Undo stays until the next change, as the Calendar's design brief (a private paper) says in its decision 14
  (`unverified`, §10 item 11).
- An undone Add or No leaves an archived file that syncs. That is the same as any archive.
- Undoing a time edit keeps D2's switch on (D2, known edge).
- A No can be undone only from its toast. A skipped meeting no longer draws, so there is nothing to press later. Taking
  back a No after that is on the later list (D11).

**Recommend:** as decided.

### D10. The read model gains nothing, and no reference moves

- **No new `State` field.** The skipped dates go to `your_week` (D5), which the page already reads at mount and when the
  day turns (`calendar.js:5`). It is the `commitments::overview` JSON (`commitments.rs:5197-5315`), not the read model.
- **`the_day` and v0.4.3's `calendar_events`** change only for a vault that holds a `one:` marker, a commitment the
  student added, or an edited class time. No fixture vault has a `commitments/` folder at all, so
  `surface-today-{s1,s1-migrated,full}.json` (`engine/tests/surface_oracle.rs`) stay byte-identical. The task that
  touches `weekcal.rs` runs the oracle and says so.
- **The eight frozen Python references** are not regenerated. The template fix (D7) touches no fixture template, and
  nothing here changes `state/calendar.md`'s format (`calfeed.rs:894-913`).
- **Constraint 6 holds.** New data reaches the page through `your_week`, never as a key on the today view
  (roadmap `:531-532`).

### D11. Left for later

- v0.4.9 (`:614`, §5.15 `:1437-1498`): move a block (F-01), resize (F-02), planned work (F-05), "Add to today" (F-06), a
  free window's "Add to calendar" (F-07), H-24's zone split and `--now` parse.
- Not placed in any release yet:
  - removing a commitment Knowlu found (phase-2 D8 stands; level "optional" frees its time);
  - taking back a No after its toast;
  - editing `from`/`until` from Details;
  - an overnight commitment shown and edited as one;
  - "No" to one night of an overnight commitment that frees that night's two halves and nothing else (D6);
  - Details edits for classes that live only in `week_template.yaml` (vaults from before commitments; new vaults have
    none, D7);
  - archiving `one:` markers whose date has passed. Each is a few hundred bytes, and one per skipped meeting.

### D12. A personal calendar link after setup

**Placed here by Quinn** ("v0.4.8 (Recommended)", 2026-12-02, `docs/specs/2026-12-01-new-semester-core-design.md:1230`;
the sources spec's D4.6, `docs/specs/2026-12-01-sources-in-the-console-design.md:441-447`). Not re-asked.

**Decided.**
- An action in Settings → Sources, "Link your calendar". It is placed the way v0.4.6 places "Link your school calendar
  again" (its D5.1 step 5): an action on the personal calendar's row if the Sources list shows one, otherwise an action
  of its own. A source never has two rows.
- It is paste only. Setup takes this link by paste too (`personal_calendar`, `app/src/onboarding.rs:446-448`;
  `paste_calendar_link`, `app/src/lms_link.rs:882-885`).
- One new console command, `link_personal_calendar(url)`, built beside v0.4.6's `relink_school_calendar` in
  `app/src/new_term.rs` (a new module in v0.4.6's C13, `docs/specs/2026-12-01-new-semester-core-design.md:931`; not a
  contract-list file) and sharing its store path. It does three things:
  1. **Check.** `validate_for("calendar_ics", …)` after the `webcal://` rewrite, as `finish_with` does
     (`lms_link.rs:858-876`). An empty calendar is accepted (`:835`). A rejected link writes nothing anywhere.
  2. **Save to the account.** `store_source(api_base, session_target(profile_id), "calendar_ics", url)`
     (`lms_link.rs:801-805`). It uses the profile's own session target, `account::session_target`
     (`app/src/account.rs:107`), which adoption already uses for the same call (`:1031`), never `PENDING_TARGET`.
     Signed out, it refuses with the sources spec's line, "Sign in to Knowlu first", and writes nothing.
  3. **Route the vault to it.** `config/ingest.yaml`'s `calendars:` must name `personal` with
     `ics_url: 'cloud:personal'`, first in the list, as setup writes it (`app/src/scaffold.rs:536-557`). The patch
     follows `restore_capability_url`'s method (`:629-651`): read through `pystr`, replace exact text, write through
     `pystr`. Four shapes are handled; any other is refused by name, with the account copy already saved and named in
     the reply:
     - `calendars: []` becomes the one-entry list;
     - a list with only `google` gains `personal` first;
     - an existing `cloud:personal` entry is left alone (a changed address needs only the account save);
     - an existing `personal` entry holding a literal address becomes `'cloud:personal'`, so the old address leaves
       the vault. Two paths leave that shape: a vault made by setup with no account (`scaffold.rs:538-540`), and
       setup's fallback when its account save failed (`restore_capability_url`, `:629-651`).
- **If the account save fails** while the student is signed in, the new address goes into the vault's `personal`
  entry instead: the first two shapes gain the entry with the literal address, and the last two have their `ics_url`
  replaced with it. This is setup's rule at Finish (`scaffold.rs:617-628`): a link is never in neither place.
- **"A vault with no account"** means only a vault setup made while signed out. Once the student is signed in, such a
  vault takes the same path as any other: the save goes to the account first, and the literal entry becomes
  `'cloud:personal'` on success. Signed out, the command refuses and writes nothing (step 2), whatever the vault holds.
- **Known limit: the link does not reach a second computer.** `config/` does not sync: it is not in `NOTE_FOLDERS`
  (`engine/src/ids.rs:23-24`), and `sync.rs` has no settings or `ingest.yaml` path. The two-desktop design's shared
  settings rows (`docs/specs/2026-09-25-two-desktop-design.md:481-484`) are not built, and no `device.yaml` exists in
  `engine/src` or `app/src`. So a link added after setup is read only on the computer that added it; on another
  computer the student links it there too. Decided here, as low-stakes.

**Why.** It is the reuse the sources spec planned (`:443-445`). Every step is an existing function, except the
`calendars:` patch.

**Waits on** v0.4.6's `relink_school_calendar` being merged. It is not in this worktree's `app/` yet. v0.4.6 depends
on v0.4.4, whose release origin/main (`5ca43c5a`) marks as waiting on draft C, which is parked. Whether any build
waits for Draft A or Draft C to be signed is with Quinn, asked 2026-12-02 and unanswered; this spec decides nothing
there. *(Changed 2026-12-02: answered; no build waits for either signature, and v0.4.4's release no longer waits on draft C. Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass.")* D12 never holds the other pieces: only A-3, U-2 and the live proof's step 7 wait on it (§9, P-1).

**Recommend:** as decided. Task A-3 is `implementer` at high, because a calendar address is "a password in disguise"
(`site/privacy.html:82`).

## 3. Vault bytes

All examples are invented. Ids and dates are placeholders. No byte format is new: every note below is a shape
`create_confirmed_as` or `create_marker_as` already writes. What is new is a body sentence, a key prefix, and two
fields the console may set.

**A commitment the student added** (`--add`, D3). The file is `commitments/library-shift.md`, from
`ingest::slugify(title)`, with `-2` on a collision (`commitments.rs:4508`, `:4307-4317`). Field order and emitters
are `create_confirmed_as`'s (`:4459-4513`): id, type, kind, level, title, course, meets, where, from, until,
source_uid, status, confirmed_at, with an absent optional field left out. `meets` goes through `write::to_literal`, so
its keys come out sorted (`days, end, start`) and times single-quoted, as the branch test pins.

```
---
id: cmt_5d2e8a1f90
type: commitment
kind: work
level: hard
title: Library shift
meets: [{days: [tue, thu], end: '21:00', start: '17:00'}]
where: Main desk
from: 2026-12-07
status: confirmed
confirmed_at: 2026-12-04
---

You added this yourself.
```

**The same, overnight** (D6): Friday and Saturday nights, 22:00 to 02:00, from input
`{"days": ["fri", "sat"], "start": "22:00", "end": "02:00", "overnight": true}`.

```
meets: [{days: [fri, sat], end: '23:59', start: '22:00'}, {days: [sat, sun], end: '02:00', start: '00:00'}]
```

**A one-time thing** ("once", D8): `days` is the date's weekday, and `from` and `until` are both that date.

```
meets: [{days: [wed], end: '20:00', start: '18:00'}]
from: 2026-12-09
until: 2026-12-09
```

**A class time and room changed in Details** (F-04, D1). Each field is one `set` record by the student via `dashboard`,
journal first, then one line replaced in place:

```
meets: [{days: [mon, wed], end: '10:15', start: '09:00'}]
where: Room 210
```

A room with `: ` in it comes out quoted by `write::to_literal`. A cleared room is `where: null`.

**"No" to one meeting** (D5). The file is `commitments/declined-<first 10 hex of sha256("one:cmt_5d2e8a1f90:2026-12-09")>.md`:

```
---
id: cmt_8c41f0a2b3
type: commitment
status: declined
source_uid: one:cmt_5d2e8a1f90:2026-12-09
---
```

**"No" to one calendar event** (D5, only if Q2 is yes): the same, with
`source_uid: one:at:2026-12-09T18:00-20:00`.

**Quoting.** `safe_dump_block` follows PyYAML, which leaves a string plain when every `:` in it is followed by
something other than a space, as here. Three tests already pin a plain key of this shape written by the real writer:
`source_uid: registrar:ua:202640-40002` in a note `create_confirmed_as` wrote (`engine/src/registrar.rs:1061`),
`source_uid: gcal-series:cs100` on an emitted card (`commitments.rs:9315`), and `source_uid: card:bui-100` on a
settled note (`app/tests/commands.rs:902`). `create_marker_as` uses the same emitter. Tasks E-2 and E-3 still pin the
exact bytes of each example above through the real writer (tests 3 and 6). Whatever they pin is the format.

**Journal.** No new record kind and no new `via`. Each write is the `create`, `set` or `delete` record that
`write::create`, `write::write_literals` or `write::delete` already writes, with the actor `student` (or the legacy
token, by `config/actor.yaml`) and the `via` `dashboard` (`journal::VIAS`).

**Config** (D12, not a note): one `calendars:` entry, as setup writes it:

```
calendars:
  - name: personal
    ics_url: 'cloud:personal'
```

## 4. Commands: what each reads, writes and exits with

**`knowlu-engine commitments --add <file>`** (new; `--today` and `--via` as `--confirm` takes them,
`engine/src/main.rs:86-110`). It conflicts with `--confirm`, `--registrar`, `--skip` and `--actor` (D3).
- **Input:**
  `{"title": str, "kind": str, "level": str|null, "meets": [{"days": [str], "start": "HH:MM", "end": "HH:MM",
  "overnight": bool?}], "where": str|null, "from": "YYYY-MM-DD"|null, "until": "YYYY-MM-DD"|null, "course": str|null}`.
  An unknown key is refused, so a page typo is not silently dropped.
- **Reads:** the file; `config/actor.yaml`; `commitments/` (for a free file name); `courses/` (only when `course` is
  given).
- **Writes:** one note under `commitments/` through `write::create`, journal first. Nothing else: no card, no series
  file, no `state/` file.
- **Prints:** `{"created": "commitments/<name>.md", "id": "cmt_…"}`. **Exit 0.**
- **Exit 2, nothing written:** the file is unreadable or not a JSON object; any field fails D3's or D6's checks; or
  `config/actor.yaml` is bad (the existing named error).
- **Not entitlement-gated.** The gated commands are `coursework`, `ingest`, `grades`, `judge` and `sync` (CLAUDE.md).
  This is the student's own write, like `write`.

**`knowlu-engine commitments --skip <file>`** (new; same flags). It conflicts with `--confirm`, `--registrar`, `--add`
and `--actor`.
- **Input:** `{"note": "cmt_…", "date": "YYYY-MM-DD"}`. If Q2 is yes, it may instead be
  `{"at": {"date": "YYYY-MM-DD", "start": "HH:MM", "end": "HH:MM"}}`. Exactly one of the two forms.
- **Reads:** the file; `config/actor.yaml`; `commitments/` (`load`); `state/calendar-series.json` and the journal
  (D2's rule, to know whether the note is busy that date and which event is its twin); `state/calendar.md` (only for
  `at`).
- **Writes:** one marker under `commitments/` through `write::create`, journal first, or nothing when that key is
  already declined.
- **Prints:** `{"declined": "commitments/declined-….md" | null, "id": "cmt_…" | null, "key": "one:…"}`. `null` means it
  was already declined. **Exit 0.** A key already in `declined` is exit 0 with `null` before any note, date or event
  check (D5, step 2).
- **Exit 2, nothing written:** unreadable input; both forms or neither; a `note` that `ids::is_id` refuses; a date
  that is not `YYYY-MM-DD` or a time that is not zero-padded `HH:MM` (D5, step 1); and, only
  when the key is not already declined: the note is missing, not confirmed, or the planning day; the date is before
  today or the note does not meet that date (the skip-blind answer); for `at`, no timed event with that exact span on
  that date. Also a bad `config/actor.yaml`.

**`knowlu-engine commitments`** with none of `--confirm`, `--registrar`, `--add` or `--skip` is unchanged: it still
always exits 0.

**Console commands** (D8, D12):

| Command | Module | Takes `view` | Runs | Locks |
|---|---|---|---|---|
| `commitment_add(view, input)` | `app/src/week.rs` | yes | `commitments --add` | `vault_io`, then the sync run lock (`week.rs:111-118`) |
| `commitment_skip(view, input)` | `app/src/week.rs` | yes | `commitments --skip` | the same |
| `set_fields` (existing) | `app/src/commands.rs` | yes | in process, `write::write_literals` | `mutate` (`:185-200`) |
| `delete_note` (existing) | `app/src/commands.rs` | yes | in process, `write::delete`, after D4's check | `mutate`; for a note under `commitments/`, also the sync run lock (D4) |
| `link_personal_calendar(url)` | `app/src/new_term.rs`, beside v0.4.6's `relink_school_calendar` | no | `validate_for`, `store_source`, the `calendars:` patch | as `relink_school_calendar` takes them (`unverified` until v0.4.6 merges) |

- Every vault write is the student, via `dashboard`. The two children run with no `--actor`, as `confirm_argv` does
  (`week.rs:17-26`). The in-process ones use `console_ctx` (`commands.rs:161-165`).
- Each new command's reply carries `error` as the engine's own line, with the prefix stripped, as `--confirm`'s does
  (`week.rs:91-94`).

**Reference docs.** `docs/reference/engine-commands.md` (the `commitments` entry, `:137-152`) and
`docs/reference/app.md` gain the two modes and three commands (task D-1).
- CLAUDE.md's line "`commitments` without `--confirm` or `--registrar` always exits 0" becomes "without `--confirm`,
  `--registrar`, `--add` or `--skip`". That is a rule file, so Quinn's word is asked now, as §12 Q3, not after the
  code merges. *(Changed 2026-12-02: asked and approved; see §12 Q3.)* E-2, which adds `--add`, does not merge until the line is changed (task D-2). Otherwise main would ship
  an exit 2 against the rule's literal text, and a reviewer applying CLAUDE.md would fail E-2, E-3 and A-2 or wave
  the rule through.
- **If Q3 is no,** *(Changed 2026-12-02: Q3 is approved, so this does not apply)* the fallback is to carry `add` and `skip` as two more keys in `--confirm`'s JSON input
  (`main.rs:94`), which the existing rule already covers: it writes as the student and exits 2 having written
  nothing. D3's and D5's checks, bytes and exits stay as specified; only the flag changes. The plan would then
  restate §4 for it.

## 5. Read model and references

- **`surface::State`: no new field** (D10). What the read model shows changes only through `WeekCalendar`, for a vault
  with a `one:` marker, a commitment the student added, or a class time the student edited.
- **`your_week`** (`commitments::overview`, `commitments.rs:5259-5315`): each commitment row gains
  `"skipped": ["YYYY-MM-DD", …]`. It always holds a list, which is empty for most rows. Any app test that pins the
  row's keys moves with it (`unverified`, §10 item 9).
- **`surface-today-{s1,s1-migrated,full}.json`: unchanged.** No fixture vault has a `commitments/` folder, and no
  fixture template has an inverted class.
- **The eight frozen Python references: unchanged** and never regenerated. `golden-today-*.md` reaches
  `WeekCalendar` through `rank`, and only D7's line could move it. D7 cannot, for the reason above.
  `calendar-snapshot-gcal.md` pins a format nothing here writes.
- **v0.4.3's `calendar_events`** (`docs/specs/2026-12-01-v043-shown-design.md:58-80`; not in this worktree's
  `surface.rs` yet) must take its events from `l.cal`, the filtered `WeekCalendar`, for D5 to reach later days. If it
  reads the snapshot directly when it lands, task E-4a points it at `l.cal`.

## 6. What must not break

1. **Proposal cards and the series file never leave the device.** `LOCAL_CARD_KINDS`, `local_card_note` and
   `state/calendar-series.json` are untouched. Both tripwires pass unchanged (`commitments.rs:6103-6111`,
   `:6113-6135`).
2. **Only a confirmed note or a decline marker syncs from `commitments/`.** The two new shapes are exactly those.
3. **The server's note-path rules stay as they are.** No `cloud/` diff, no migration.
4. **`commitments` with no write flag always exits 0.** `--add` and `--skip` exit 0 or 2, and on 2 they write nothing:
   no note, no journal record, no `tmp` leftovers (the app deletes the input file either way, `week.rs:81`).
5. **Journal first, single-line surgery, one emitter.** No note is parsed and re-dumped. `meets` is one line
   (`front_matter` refuses anything else, `commitments.rs:475-496`).
6. **Judge once.** No agent re-sets a field the student set. An agent's change to a commitment is still a check card,
   never an amend. A note with no key is never touched by an agent.
7. **`rank` stays deterministic and calls no model.** D2's journal read is a file read. The same vault gives the same
   week.
8. **`commands.rs` computes nothing.** Every check is an engine function. The app only routes values and writes temp
   files.
9. **No single-user assumption.** Nothing names a vault, a profile or an account. The session target comes from the
   profile's own derived id (`Settings.profile_id`, `app/src/state.rs:9-14`). The actor comes from
   `config/actor.yaml`.
10. **Frozen references and the three read-model references** do not move (§5).
11. **`commitment_busy_on` and `WeekCalendar` agree** on every date, with skips and D2 (the test at
    `commitments.rs:8977-9023`, extended).
12. **A calendar address is never logged,** never in a reply's `error`, and never in the vault when the account holds
    it (D12; `site/privacy.html:82`).
13. **Every gate holds:** `cargo build --workspace` and `cargo test --workspace` green with 0 warnings (the one `.rsrc`
    line accepted), the eol check, and SHA-pinned actions.

## 7. Tests

Each is written before its code (TDD). All data is invented; no real class, school or person.

**Engine, `engine/src/commitments.rs`:**
1. Carried unchanged: the branch plan's test 45, `a_meets_edit_passes_only_as_a_valid_list_on_a_confirmed_class`
   (branch `:11766-11829`), from `3de33f9c` with `d14e0fcb`'s full-line assertion.
2. `a_where_edit_passes_only_as_one_line_of_at_most_80`. It accepts `Room 210`, `Hall: B` (its literal quoted), a
   string of 80 characters, null and `""` (null and `""` give the literal `null`). It refuses 81 characters, a line
   break, a number and a list. It refuses a decline marker, the planning day and a task, as the `meets` test does. A
   check writes nothing.
3. `add_writes_one_confirmed_note_as_the_student`. It pins the whole file of §3's first example through the real
   writer (the id is read back, not guessed). The journal's `create` record comes first, with the vault's token as
   actor and `dashboard` as via. The body is "You added this yourself." A second row: `--add` with `kind: event` also
   writes "You added this yourself." (`create_confirmed_as` tests `kind == event` before any key test,
   `commitments.rs:4490-4494`).
4. `add_refuses_bad_input_and_writes_nothing`. A table: not JSON; not an object; an unknown key; an empty or 201-char
   title; a title with a line break; kind `planning-day` or `urgent`; level `high`; `meets` empty; an unknown day; a
   repeated day; `start == end`; an end before the start without `overnight`; `overnight` with an end after the start;
   `where` of 81 characters; `from` after `until`; a `course` with no note; a bad `config/actor.yaml`. After each: no
   file in `commitments/`, and no journal record.
5. `an_overnight_entry_is_written_as_two`. §3's overnight bytes. Friday 22:00 to midnight and Saturday 00:00 to 02:00
   are busy in `free_blocks_to_midnight` and `spans_on`. "Once" overnight writes `until` as the next date.
   `commitments_at_midnight` (`weekcal.rs:1423-1443`) passes unchanged.
6. `skip_writes_one_marker_with_a_one_key`. §3's marker bytes and its path. A second skip of the same meeting exits 0
   with `declined: null` and writes nothing, also when run with `--today` after that date (the declined check comes
   first, D5 step 2). An `optional` note's meeting can be skipped. Key equality is pinned: the printed `key`, the
   marker's `source_uid` and the key the week calendar matches on are the same string, formatted from the parsed values
   (for the `at` form, if Q2 is yes, exactly `one:at:2026-12-09T18:00-20:00`).
7. `skip_refuses_bad_input_and_writes_nothing`. A table: both forms, neither, a missing note, a marker, the planning
   day, a `note` that `ids::is_id` refuses (`cmt_xyz`, `../x`), a past date, a date the note does not meet, an `at`
   with no such event, a bad `config/actor.yaml`. Rows for strict parsing (D5 step 1), each refused at exit 2 before
   the declined check: a date `2026-12-9`; and, in the `at` form (if Q2 is yes), a time `18:00:00`, `18:0` or `6:00`.
8. `one_keys_answer_no_series`. With a `one:` marker present, the proposals, the uncovered courses and
   `detect_changes`' output are identical to those without it.
9. `the_delete_check_allows_only_an_unkeyed_note_or_a_one_marker` (D4). It also refuses a keyed note, a series
   marker, a card marker and the planning day. A path outside `commitments/` passes.
10. `overview_lists_skipped_dates` (D5). Today and later only, sorted; empty for a note with none.
11. The agreement test (`:8977-9023`) is extended with a skipped date and with a student-edited series note. In each
    case `commitment_busy_on` and `WeekCalendar::for_vault` give the same busy time.

**Engine, `engine/src/weekcal.rs`:**

12. `a_skipped_meeting_is_free_and_its_twin_event_is_gone`. A weekly note, plus a snapshot event with its exact span on
    the skipped date and on the next week's date. The skipped date is free in `free_blocks`. The next week is still
    busy. `the_day` draws neither block on the skipped date.
13. `a_skipped_meeting_inside_the_horizon`. The same on the instances path.
14. `a_student_meets_edit_beats_the_series_instances` (D2). A `gcal-series:` note meeting Mon/Wed 09:00–09:50, with
    matching instances and a snapshot event at each, and a student `set` moving `meets` to 10:00–10:50. Before the
    `set`, the instances are busy. After it, 10:00–10:50 is busy, and 09:00–09:50 is free in both `free_blocks` and
    `free_blocks_to_midnight`. `events_on` returns no event at 09:00, so `the_day` draws nothing there
    (`surface.rs:1241-1248` draws from `events_on`; checked through it so the test stays in `weekcal.rs`). An agent's
    `set` changes nothing. A vault with no series reads no journal (shown through a test seam the task chooses).
15. `free_blocks_counts_no_minute_twice_for_an_inverted_class` (D7). It also checks `existing_blocks_are_unchanged`
    (`:1478-1496`) and `an_inverted_class_counts_no_minute_twice` (`:1446-1454`) still pass.
16. (Only if Q2 is yes) `an_at_skip_frees_exactly_that_event`. Another event at another time the same day stays busy.

**Contract list, `engine/src/sync.rs`:**

17. In `local_card_note_matches_by_actor_or_kind_not_by_a_body_line` (`:2717-2738`): both `one:` marker forms return
    `None`, so they sync.

**Engine binary, a new `engine/tests/commitments_own.rs`:**

18. `--add` and `--skip` run as the real binary on a scratch vault. Exit 0 prints the report. Exit 2 leaves the vault's
    bytes, file list and journal identical. Each conflicting flag pair is refused by `clap` before any read, and so is
    `--actor` beside `--add` or `--skip` (D3). It is split in two halves so neither PR is red: 18a, the `--add` half,
    lands with E-2; 18b, the `--skip` half, lands with E-3.

**App:**

19. Carried: test 46, the two functions in `app/tests/commands.rs`
    (`set_fields_writes_one_canonical_meets_line_as_the_student`,
    `set_fields_refuses_a_bad_or_misplaced_meets_and_writes_nothing`), with its `EDITABLE.len()` assertion moved from
    15 to 16 for `where` (D1). Plus the same pair for `where`.
20. `commitment_add` and `commitment_skip`: argv builders (as `confirm_argv` is tested); a held sync lock answers the
    named line and runs no child; the temp file is gone afterwards, on success and on an engine exit 2 alike (§6
    item 4).
21. `delete_note` on a keyed commitment is refused by name, and the note does not move. With the sync run lock held,
    `delete_note` on a note under `commitments/` answers the named line and moves nothing; a path outside
    `commitments/` is unaffected (D4).
22. `app/tests/ui_shell.rs`: the console count, with the reason, and `VIEWED` (pin 11, automatic).
    `app/tests/handler_lists.rs` names the three commands.
23. `app/tests/ui_calendar.rs`:
    - Add sends `commitment_add` with the view.
    - Details edits send `set_fields` with `meets` or `where`.
    - No sends `commitment_skip`.
    - Undo sends `delete_note` with the returned id.
    - Remove writes nothing for 10 seconds.
    - `expand` leaves out `skipped` dates.
    - Remove shows only when `source_uid` is null.
24. D12:
    - a rejected link writes nothing and calls no store;
    - the `calendars:` patch handles each of D12's four shapes, and refuses any other by name;
    - signed out, it refuses before any write;
    - the store call gets `session_target(profile_id)`, never `PENDING_TARGET`;
    - a failed store puts the address in the vault;
    - no reply, log line or `error` string contains the address.
    The fetch and the store are passed in as `finish_with`'s are (`lms_link.rs:858-863`). The tests never leave the
    machine.

**Whole workspace:** `engine/tests/surface_oracle.rs` and the frozen-reference tests pass with no fixture changed.

## 8. The live proof

The main session runs it on staging: a dev build, two scratch profiles on scratch vaults (`scripts\scratch-vault.ps1`),
one staging account, driven through the DOM only. No subagent holds a session. It extends the roadmap's
(`:1410-1435`).

On profile A:
1. On the Calendar, add a shift: work, hard, Tue and Thu 17:00–21:00, with a room. The block appears. Home's free time
   for Tuesday drops by four hours, and the plan refits.
2. Add a Friday night shift, 22:00–02:00, "ends the next day". Friday evening and early Saturday are busy.
3. Open a class's Details. Change its room, then its start time. The block moves, and that day's free time follows. If
   the class is a calendar series, check the next week too, and check that the old hour is free and draws no block,
   though the student's own calendar still holds the class there (D2).
4. Say No to one meeting of that class. That date frees and the next week's meeting stays. Undo once, see it return,
   then say No again.
5. Remove the Thursday shift you added: wait out the 10 seconds. Then try Remove on a found class: it is not offered.
6. If Q2 is yes: say No to a dashed event from the personal calendar. Its time frees.
7. In Settings → Sources, link a personal calendar by pasting its secret address. Run a slot. Its events appear.

Then sync, and on profile B (same account, second scratch vault), sync:

8. B shows the shift, the room and time change, the skipped meeting, the Friday night shift, and (if done) the `at`
   decline.
9. B has no proposal card for any of them. Its `commitments/` holds exactly the confirmed notes and markers A wrote.

The PR says what was run and what was seen. Afterwards both scratch profiles are removed (profile, vault, credentials,
autostart). Production is not touched.

## 9. Tasks

This is the outline the plan (see the header) turns into dispatches; the plan's fidelity ledger is what a reviewer
checks against. The models and effort are the lowest-cost map of 2026-12-01
(`docs/notes/2026-12-01-model-and-effort-lowest-cost.md:23-27`). It moves `implementer` from CLAUDE.md's `high` to
`medium` and `docs-keeper` from `medium` to `high`; the main checkout's CLAUDE.md does not show that change yet. Nothing delegated
runs on Fable. Every task that changes code ends with `reviewer` (Opus 5.5, high) on its diff. `contract-reviewer`
(Opus 5.5, xhigh) also reads every diff marked CR.

| Task | Agent, model, effort | Files | What, and why this agent |
|---|---|---|---|
| **E-1** | `implementer`, Opus 5.5 medium | `engine/src/commitments.rs` (the console-edit region only) | D1, engine half. Cherry-pick the branch's three engine commits in order, `3de33f9c`, `47a6df88`, `d14e0fcb`, taking `engine/src/commitments.rs` only (the review report `d14e0fcb` adds stays with the branch's record). Whether they apply cleanly to main is E-1's first check; the context matches (`CONSOLE_FIELDS` still at `:3646`). Then add `where` and its literal function. Tests 1-2. A specified carry, checked by its tests. CR, because it is the carried note write. |
| **W-1** | `implementer`, Opus 5.5 medium | `engine/src/weekcal.rs` (`class_busy` and its doc lines only) | D7. Test 15. Small, and its own file region. |
| **C-1** | `contract-engineer`, Opus 5.5 xhigh | `engine/src/sync.rs` (its test module only) | Test 17. Only `contract-engineer` edits `sync.rs`. A test-only diff. CR. |
| **X-1** | `test-writer`, Opus 5.5 high | new `engine/tests/commitments_own.rs` | Test 18, written first from §4, in two halves: 18a (`--add`) is committed on E-2's branch and creates the file; 18b (`--skip`) is added on E-3's branch. Each half fails until its own task lands, and neither PR carries the other's red half. |
| **E-2** | `implementer`, Opus 5.5 medium | `engine/src/commitments.rs`, `engine/src/main.rs`, `engine/src/cli.rs` | D3, D6, D4's check. `--add`, the overnight split, the body branch, the delete check. Tests 3-5 and 9. A new mode on a known pattern (`--confirm`). |
| **A-1** | `implementer`, Opus 5.5 medium | `app/src/commands.rs` (`EDITABLE`, `set_fields_inner`), `app/tests/commands.rs` (test 46) | D1, app half. Cherry-pick the branch's three app commits in order, `6a0a2eae`, `2c0875a9`, `88f36279`, taking the two files only (`88f36279`'s review report stays with the record). Whether they apply cleanly is A-1's first check; the context matches (`EDITABLE` still at `:149`). Then route `where`, and move test 46's count from 15 to 16. Test 19. CR, as E-1. |
| **E-4a** | `implementer`, Opus 5.5 medium | `engine/src/weekcal.rs` (the `for_vault_with_warnings` wiring only), `engine/src/commitments.rs` (the D2 function only); `engine/src/surface.rs` only if needed (see What) | D2: the D2 function (the instances filter), its event drop, and the `for_vault_with_warnings` wiring. Tests 11 (the D2 half) and 14. Runs before E-3, because `--skip` checks the meeting under D2's rule on this function's map. Measures D2's journal read and reports it. It touches `surface.rs` only to point v0.4.3's `calendar_events` at `l.cal`, or to pass `surface.rs:2492`'s journal in; if it does, it says so, runs `engine/tests/surface_oracle.rs`, and takes its turn on that file after whichever lane holds it. CR. |
| **E-3** | `implementer`, Opus 5.5 medium | `engine/src/commitments.rs`, `engine/src/main.rs`, `engine/src/cli.rs` | D5: the `one:` keys, `--skip` on E-4a's map, `commitment_busy_on`'s skip, `skipped` in the overview. Tests 6-8, 10 and 18b. CR: this is the namespace. |
| **E-4b** | `implementer`, Opus 5.5 medium | `engine/src/weekcal.rs`, `engine/src/commitments.rs` (`Commitments::spans` only) | D5's effect: `CommitmentSpan.id`, the `active_spans` skip, the twin and `at` drops. Tests 11 (the skip half), 12, 13 and 16. After E-3. CR. |
| **A-2** | `implementer`, Opus 5.5 medium | `app/src/week.rs`, `app/src/main.rs`, `app/src/commands.rs` (`delete_note_inner`), `app/static/js/data.js` (the `VIEWED` line only), `app/tests/ui_shell.rs` (the count), `app/tests/handler_lists.rs` | D8's two commands and D4's wiring (the delete check and the sync run lock). Tests 20-22. The pins must move with `main.rs`, so one task holds them all. |
| **U-1** | `console-ui`, Opus 5.5 high | `app/static/js/pages/calendar.js`, `calendar_data.js`, the Calendar's stylesheet, `app/tests/ui_calendar.rs` | D8 and D9: Add, Details edits, No, Remove, Undo, the uncovered event's Add and No, `skipped` in `expand`. Test 23. `app/static` is `console-ui`'s. |
| **A-3** | `implementer`, Opus 5.5 **high** | `app/src/new_term.rs` (v0.4.6's C13 module, beside `relink_school_calendar`), `app/src/scaffold.rs` (a new patch function beside `restore_capability_url`), `app/src/main.rs`, `app/tests/ui_shell.rs`, `app/tests/handler_lists.rs`, its own test file | D12. Test 24. High, because a capability URL could leak. CR. |
| **U-2** | `console-ui`, Opus 5.5 high | `app/static/js/carried/sources.js` (already on main; v0.4.3's T13, v0.4.4's T9a and v0.4.6's C15a edit it first, sources spec `:1358`, new-semester spec `:933`), its `ui_*` test | D12's action in Settings → Sources. |
| **D-1** | `docs-keeper`, Sonnet 5.5 high | `docs/reference/engine-commands.md`, `docs/reference/app.md`, `HANDOFF.md` | The two modes and three commands; H-24's two gaps closed. After the code merges. |
| **D-2** | `docs-keeper`, Sonnet 5.5 high | `docs/specs/2026-09-24-commitment-model-phase2-design.md` (a dated A19 line under D5), `CLAUDE.md` (the `commitments` line) | **Waits for Quinn's word**: the A19 line on Q1's answer, the CLAUDE.md line on Q3's yes. It runs as soon as both are answered and merges before E-2 (§4, "Reference docs"). CLAUDE.md is applied to the main checkout by hand after review. *(Changed 2026-12-02: Q1 and Q3 were answered on 2026-12-02. D-2 (`docs-keeper`) writes only the A19 line. The main session makes the CLAUDE.md line in the lane PR, before E-2 merges; no `docs-keeper` edits CLAUDE.md.)* |
| **I-1** | `integrator`, Opus 5.5 high | none | The merge train, in wave order, each PR on green CI and reviewer PASS. |
| **P-1** | main session | none | §8's live proof on staging. Steps 1-6, 8 and 9 run when the rest merges; step 7 runs when A-3 lands. D12 never holds the other pieces. |

**Waves:**

| Wave | Tasks, in parallel | Needs |
|---|---|---|
| 1 | E-1, W-1, C-1, X-1; D-2 once Q1 and Q3 are answered | nothing; D-2 needs Quinn's two answers *(Changed 2026-12-02: both are answered, so D-2 starts in wave 1, for the A19 line only)* |
| 2 | E-2 (with 18a), A-1 | E-1 (same file, and A-1 calls E-1's `where` literal function). E-2 also needs D-2's CLAUDE.md line merged. |
| 3 | E-4a, then E-3 (with 18b), then E-4b; A-2 | E-2. A-2 needs E-2 and A-1. |
| 4 | U-1; A-3 | U-1 needs A-2 and E-3. A-3 needs A-2 and v0.4.6's command merged. |
| 5 | U-2, D-1 | A-3; all code merged |
| 6 | P-1 | steps 1-6, 8 and 9: everything but A-3 and U-2 merged; step 7: A-3 landed. Whether any build waits for Draft A or Draft C to be signed is with Quinn, asked 2026-12-02 and unanswered. *(Changed 2026-12-02: answered, none does; see below.)* |

**Files that force an order:**
- `engine/src/commitments.rs`: E-1, E-2, E-4a, E-3, E-4b, one at a time.
- `engine/src/main.rs` and `cli.rs`: E-2, then E-3.
- `engine/src/weekcal.rs`: W-1, then E-4a, then E-4b.
- `app/src/commands.rs`: A-1, then A-2.
- `app/src/main.rs`, `ui_shell.rs`'s count and `handler_lists.rs`: A-2, then A-3.
- `data.js`'s `VIEWED`: A-2, then U-1 sends the commands.
- Across releases: the console-edit region of `engine/src/commitments.rs` and `set_fields_inner` in
  `app/src/commands.rs` go after v0.4.3's T-04, which adds `check_course_status` beside `check_console_edit` and a
  status call in `set_fields_inner` (`docs/plans/2026-12-01-v043-t04-end-this-class-plan.md:26-37`;
  `commands.rs:213-233`) and is not merged yet. A conflicted cherry-pick (E-1, A-1) keeps both changes, and the PR
  names the resolution for `contract-reviewer`.

**What waits for Quinn:** the v0.4.8 tag; D-2 (signed text and a rule); Q1 before E-1 and A-1 merge; Q3 before E-2
merges; Q2 before the `at` form is built (E-3 and U-1 build it only on a yes). *(Changed 2026-12-02: Q1, Q2 and Q3 are answered yes; only the tag waits for Quinn.)* Nothing moves money or touches
production. No task waits for any tag: finished work merges to main on green CI and a passing review, and every tag
is still asked of Quinn (PR #125, which records this in HANDOFF §1 and in dated roadmap markers). Asked whether
finished work waits for a v0.4.2 release:

Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"

Whether any build waits for Draft A or Draft C to be signed is with Quinn, asked 2026-12-02 and unanswered; it bears
on A-3 through v0.4.6 and v0.4.4 (D12, "Waits on").

**Changed 2026-12-02: answered.** Asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in): Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." So no build waits for either signature. A-3 and U-2 still wait for v0.4.6's `relink_school_calendar` to be merged, which is a code dependency; the hold on draft C is gone. Q1, Q2 and Q3 of §12 are answered too (below), so D-2 no longer waits for Quinn's word; the A19 line and the CLAUDE.md line are still not written.

## 10. Unverified

Each item has the check that settles it. The reviewer starts here.

1. **The branch code.** *Settled in round 1:* D1's citations match `origin/feat/o3-long-onboarding`. The carry is six
   commits, three per half (D1), not the two code commits alone. *Still open:* whether they cherry-pick cleanly onto
   main; that needs a cherry-pick, and it is E-1's and A-1's first check.
2. **Where test 46 lives.** *Settled in round 1:* `app/tests/commands.rs`, two functions (D1). Test 45 is the engine
   test, test 1 here.
3. **The emitted quoting of a `where` value** (§3). *Check:* test 2 pins it through the real writer. The `one:` key's
   plain form is already pinned for keys of the same shape (§3, "Quoting"); tests 3 and 6 pin this release's exact
   bytes.
4. **D2's journal read cost** on a large journal. *Check:* E-4a times a state build on a scratch vault with a semester of
   journal records and a series-backed note, with and without the read, and reports both.
5. **v0.4.3's `calendar_events` source.** It is not in this worktree's `surface.rs`. *Check:* when it merges, whether it
   reads `l.cal`.
6. **v0.4.6's `relink_school_calendar`.** *Settled in round 1:* its module is a new `app/src/new_term.rs` (C13,
   `docs/specs/2026-12-01-new-semester-core-design.md:931`), not a contract-list file. *Still open:* its locks, and
   whether it has merged. It is not in this worktree's `app/`. *Check:* before A-3 starts.
7. **How a second computer learns of a personal calendar.** *Settled in round 1:* it does not; a link added after setup
   is read only on the computer that added it. This is a known limit, decided in D12.
8. **`load` reads `where: null` as no room.** *Check:* test 2 loads the note after clearing.
9. **Whether an app test pins `your_week`'s row keys.** *Check:* `git grep -n '"source_uid"' app/tests` before E-3.
10. **`set_fields` holds no sync run lock** (`commands.rs:185-200`), while `--confirm` does (`week.rs:103-118`). So a
    slot's `sync` child could pull a commitment note while a `meets` edit writes it. This is today's behaviour for
    `kind` and `level`, and F-04 adds two fields to it. *Check:* whether `sync`'s own conflict handling makes it
    harmless. If it does not, the fix is a separate small change, not part of this release. `delete_note` on a note
    under `commitments/` (Remove and both Undos) does take the lock in this release (D4), so this item is `set_fields`
    alone.
11. **What the Calendar's design brief (a private paper) says.** It is not in the repository, so no reviewer can check
    from here its decision 14 (Add and No on the unanswered item, D8; Undo until the next change, D9), its dashed
    "is this yours?" block (§1 item 5, D8), or its Calendars list (Work, Clubs, Personal) and keys. These are
    `unverified`; U-1 is briefed from the paper itself. None of them is in `calendar.js` today, as far as `:1-30`
    shows. U-1 checks that `A` is a free key.
12. **The console count** when this lands (D8). *Check:* A-2 counts `run_console`'s list.

## 11. Before the pilot

No sentence is edited now (Quinn, 2026-12-02). These should be read again before the pilot:
- `site/privacy.html:63`, "Only what you confirm or decline is copied". Commitments the student adds, and single
  meetings (and, with Q2, single calendar events) they say No to, now sync too. The `at` key holds a date and two
  times.
- `site/privacy.html:80`, "the classes and other commitments you confirm". It should also cover the ones they add.
- `site/privacy.html:82` already covers "the secret address of your own calendar if you add one" (D12).

## 12. Questions for Quinn

1. **May a student change a class's days, times and room in its Details, and keep their version?** This is A19, which
   you signed for days and times on 2026-10-24 on a branch that never merged. It now adds the room. After an edit, a
   later calendar change to that field is not offered again. A later change from the school's schedule comes as a
   card to accept or skip. Undoing the edit does not hand the field back to the calendar. **Recommend: yes.** *Why:* a
   student who knows the room moved should not wait for the calendar to catch up, and the rule that keeps their edit
   already exists.

   Quinn, 2026-12-02: "Yes (Recommended)"
2. **May "No" also apply to an event from their own calendar that they never added?** Today the Calendar draws such an
   event, on today only, as a soft block marked "from your calendar", and it always counts as busy. The Calendar's
   design brief draws it as a dashed "is this yours?" block. With yes, No frees that time on every computer. The synced
   marker holds the date and times, never the title. **Recommend: yes.** *Why:* the design brief has the Calendar ask
   "is this yours?", so a No is the other half of that question. Without it, a shared or family event blocks the plan
   with no way out but editing their own calendar.

   Quinn, 2026-12-02: "Yes (Recommended)"
3. **A rule, not a product question: may CLAUDE.md's line "`commitments` without `--confirm` or `--registrar` always
   exits 0" also name `--add` and `--skip`?** Both write as the student and exit 2 having written nothing on bad input,
   as `--confirm` does. The edit lands before `--add` merges, so main never ships against the rule. **Recommend: yes.**
   With no, `add` and `skip` ride inside `--confirm`'s input instead (§4).

   Quinn approved all three small CLAUDE.md edits the releases need, among them "commitments names --add, --skip" (v0.4.8: the commitments line also names `--add` and `--skip`, which write as the student and exit 2 on bad input, like `--confirm`; this is this question, 2026-12-02). The main session makes the edit in the lane PR that needs it; it is not made yet.

## 13. What round 1 changed

Review `docs/reports/2026-12-02-v048-calendar-own-things-spec-review.md`, and the round-1 fact-check.

- **I1** D2's function also drops timed events at a removed source's instance spans; D5's twin for an edited note is the instance span; test 14 and §8 step 3 check the old hour is free and undrawn.
- **I2** `--skip` returns `declined: null` at exit 0 for an already-declined key before any other check, then checks the meeting against the skip-blind answer (D5, §4, test 6).
- **I3** D1, E-1, A-1 and tests 1 and 19 name all six commits by task; test 46 is the only app test, in `app/tests/commands.rs`; its count moves to 16; §10 items 1-2 settled.
- **I4** The CLAUDE.md rule line is asked now as §12 Q3 (a rule), D-2 lands before E-2 merges, and the fallback on a no is named in §4.
- **I5** The header says a plan with a fidelity ledger follows before any task; tests 4, 6, 7 and 20 gain the four missing rows; D5 requires `ids::is_id`.
- **M1** D6 records "No to one night frees the wrong half" as a known limit, decided; D11 lists the fix as later.
- **M2** Deletes under `commitments/` take the sync run lock (D4, §4 table, A-2, test 21); §10 item 10 is now `set_fields` alone.
- **M3** `--add` and `--skip` refuse `--actor` through `clap` (D3, §4); test 18 covers it.
- **M4** D12's patch gains the literal-address shape, says what a failed save writes for each shape, and defines "a vault with no account".
- **M5** §10 items 6 and 7 settled: `app/src/new_term.rs` is named (D12, §4, A-3); the link not syncing is a known limit in D12, and §1 item 7 says so.
- **M6** E-4 names `surface.rs` as conditional and runs the oracle if it touches it.
- **M7** Test 18 is split: 18a with E-2, 18b with E-3 (§7, X-1, waves).
- **M8** "The Calendar's design brief (a private paper)" everywhere; added to Authority beside the other two papers.
- **M9** Q1 says that undoing the edit does not hand the field back to the calendar.
- **Fact-check, §3 quoting** Rewritten: three tests already pin the plain key form (`registrar.rs:1061`, `commitments.rs:9315`, `app/tests/commands.rs:902`); tests 3 and 6 stay.
- **Fact-check, tests 45 and 46** Test 45 is the engine test (test 1), test 46 the app test (D1, test 19; with I3).
- **Fact-check, commit ids** Six commits, three per half, carried by E-1 and A-1 (with I3).
- **Fact-check, the dashed block** §1 item 5, D8 and Q2 now describe today's soft "from your calendar" block and name the dashed block as the design brief's.
- **Fact-check, roadmap quote** D1 quotes "It is not built a second time." at `:1417`.
- **Fact-check, `local_card_note`** D5 describes it as matching `kind` or `created_by` on any note (`sync.rs:521-533`).
- **Fact-check, `sources.js`** U-2 says the file is already on main and is edited first by v0.4.3, v0.4.4 and v0.4.6.
- **Not checkable, the design brief** Its decision 14, dashed block and Calendars list are marked `unverified` in §10 item 11.
- **Not checkable, the cherry-picks** Still open; E-1's and A-1's first check (§10 item 1).
- **Not checkable, model and effort** §9 now cites the map, `docs/notes/2026-12-01-model-and-effort-lowest-cost.md:23-27`, and says where it departs from CLAUDE.md's table.
- **Not checkable, D2's journal read** No change; it stays E-4's measurement (§10 item 4).

## 14. What round 2 changed

Re-review `docs/reports/2026-12-02-v048-calendar-own-things-spec-rereview.md`. There is no third round.

- **R2-1** E-4 is split: E-4a (the D2 function, its event drop, the wiring; tests 11 D2 half and 14) runs before E-3; E-3 holds the keys, `--skip` on E-4a's map, `commitment_busy_on`'s skip and `skipped` (tests 6-8, 10, 18b); E-4b follows (`CommitmentSpan.id`, the `active_spans` skip, the twin and `at` drops; tests 11 skip half, 12, 13, 16). Waves, file order, and D2's, §5's and §10 item 4's references to E-4 now name E-4a.
- **R2-2** D5 step 1 parses dates and times strictly (`YYYY-MM-DD`, zero-padded `HH:MM`), refuses anything else at exit 2, and formats the key from the parsed values; §4's exit-2 list says so; test 7 gains the strict-parse rows and test 6 pins key equality.
- **R2-3** §9 gains a cross-release row: the console-edit region of `commitments.rs` and `set_fields_inner` go after v0.4.3's T-04; a conflicted cherry-pick keeps both changes and the PR names the resolution for `contract-reviewer`.
- **R2-4** Test 3 gains a row: `--add` with `kind: event` writes "You added this yourself."
- **R2-5** (a) P-1 runs steps 1-6, 8 and 9 when the rest merges and step 7 when A-3 lands; D12 never holds the other pieces, and D12's "Waits on" names draft C's hold and Quinn's open question on Draft A and Draft C. (b) §9 now says the main checkout's CLAUDE.md does not show the model map yet.
- **Controller notes** §9's "What waits for Quinn" records Quinn's answer of 2026-12-02 that no task waits for a tag (PR #125), and that whether any build waits for Draft A or Draft C to be signed is with Quinn and unanswered.
