//! The read model — everything the console page shows, computed from the vault and never written
//! back. Port target: S2's `engine/surface.py`, which was designed and never built; the console
//! spec (2026-09-02) §4 is the contract. Two rules the whole module keeps:
//!
//! * **Never writes.** Not `today.md`, not a run record, not a journal record. `build_state` is
//!   byte-compared before/after on every fixture. So nothing here calls `process_approvals`,
//!   `defer_over_budget`, `emit_digest`, `write_roster`, `info_pass`, `load_calendar_events` or
//!   `ensure_ids` — every one of those writes or fetches. The one writer kept beside its reader is
//!   `write_course_order`, the generated `state/course-order.json` cache that `rank` calls; nothing
//!   `build_state` reaches calls it.
//! * **Shared logic has one implementation.** The status word, the capacity sentence and
//!   `due_move` come from `render`; the ranking from `ranking`; nothing is re-derived here.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::civil::{Date, DateTime};
use serde::Serialize;
use serde_yaml_ng::Mapping;

use crate::models::{apply_slice_default, load_task_notes, Task};
use crate::planning::{load_planning, PlanningConfig};
use crate::ranking::{designate_today_explained, partition_must_do, plan_at, rank, DeadlinePlan, Take};
use crate::render::{capacity_breakdown, py_float, round2, runway_days, short_date, status_word};
use crate::scheduling::{add_days, days_between, slack_days, DEFAULT_BUFFER_DAYS};
use crate::weekcal::WeekCalendar;

pub const SPILL_CAP: i64 = 120;
pub const BLOCK_MINUTES: i64 = 30;
/// `delta.records` newest-first bound — a page must never be asked to render an unbounded diff.
pub const DELTA_RECORD_CAP: usize = 200;

/// `-0.0` prints as `-0.0` through `py_float`; an empty sum is `0.0`. Apply at every summed hours
/// field before it is stored (total_hours, hours per group, spare_hours, open_hours,
/// commitments_hours, undated_hours, bucket hours).
fn nz(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum View {
    Today,
    Overdue,
    Week,
    Later,
    #[serde(rename = "all")]
    AllActive,
    Decisions,
    GoodToKnow,
    Issues,
    Runs,
}

impl View {
    pub fn parse(name: &str) -> Option<View> {
        Some(match name {
            "today" => View::Today,
            "overdue" => View::Overdue,
            "week" => View::Week,
            "later" => View::Later,
            "all" => View::AllActive,
            "decisions" => View::Decisions,
            "good-to-know" => View::GoodToKnow,
            "issues" => View::Issues,
            "runs" => View::Runs,
            _ => return None,
        })
    }

    pub fn name(&self) -> &'static str {
        match self {
            View::Today => "today",
            View::Overdue => "overdue",
            View::Week => "week",
            View::Later => "later",
            View::AllActive => "all",
            View::Decisions => "decisions",
            View::GoodToKnow => "good-to-know",
            View::Issues => "issues",
            View::Runs => "runs",
        }
    }
}

/// The vault, read once for one page. Every builder takes `&Loaded`; none re-reads `tasks/`.
pub struct Loaded {
    pub tasks: Vec<Task>,
    pub metas: BTreeMap<String, Mapping>,
    pub unreadable: Vec<String>,
    pub cal: WeekCalendar,
    pub planning: PlanningConfig,
    pub ranked: Vec<Task>,
    /// The deadline plan `ranked` is the order of; `plan.order == ranked`.
    pub plan: DeadlinePlan,
    /// The civil moment the plan was made at, only when it is on `today` (the day `plan_at` runs
    /// the formula for); `None` is the plain pressure order and the date-rule groups.
    pub moment: Option<DateTime>,
    pub takes: Vec<Take>,
    /// §6.4's "what moved": today's plan against the day's first window (or, in the `--window`
    /// preview, against the current window). `None` with no planning-day note, and whenever the
    /// windows or the plans are equal.
    pub moved: Option<crate::commitments::Moved>,
    /// The accepted events `archive/` and `commitments/` name, read once for the page (T4b).
    pub(crate) accepted: AcceptedEvents,
}

/// One lane-shaped instance of an accepted event (all-day, multi-day or zero-length).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LaneInstance {
    pub uid: String,
    pub title: String,
    pub first: Date,
    pub last: Date,
}

/// What the page reads as accepted: the uid set, and the instances the all-day lane draws.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct AcceptedEvents {
    pub uids: std::collections::BTreeSet<String>,
    /// De-duplicated by uid, in `(first day, title, uid)` order, so the lane's order is total.
    pub lane: Vec<LaneInstance>,
    /// The day each executed card in `archive/` was executed (its `executed_at`), keyed by the
    /// card's `id:`: what the label "from your answer to the series on <day>" names.
    pub executed_on: BTreeMap<String, Date>,
    /// The uids each executed `event-accept` or `event-check` card lists in its own `instances:`,
    /// keyed by the card's `id:`: a uid listed on the card its carry line names was answered on
    /// that card, not through its series.
    pub listed_by: BTreeMap<String, std::collections::BTreeSet<String>>,
}

/// What `archive/`, `commitments/` and the ledger say the student accepted (spec §4.2's lane,
/// Q1b (i), P4, P8, PQ3, PQ5, P17). Read-only. The lane and `eventcarry::remove_lane_date` (T4d)
/// read this one definition, so a date the lane draws is a date the student can remove.
///
/// - `archive/`: every `executed` `event-accept` or `event-check` card's `instances:`. Each
///   instance's uid is accepted; one whose [`crate::eventaccept::shape`] is all-day, multi-day or
///   zero-length (a lane shape) is also a lane instance, its days `first..=last`. An `instances:`
///   entry that does not read back is skipped, as is an unreadable note. The scan also keeps each
///   executed card's `executed_at` day and its listed uids, keyed by its `id:`.
/// - `commitments/`: the `source_uid` of every confirmed `kind: event` note, which the carry books
///   for a later instance of an accepted series (a card names only the instances it listed).
/// - `ledger`: every uid whose entry has `carry` is accepted, and is a lane instance, whatever its
///   verdict, when its carry span is a lane shape. A lane instance is drawn with its entry's carry
///   span whenever it has one (the last same-card carry line, PQ5), else its card's entry. A carry
///   span that is not a lane shape (PQ7: a date moved to clock hours) takes the uid out of the lane.
/// - A uid whose entry is `declined` is neither accepted nor a lane instance, whichever source
///   named it (P17).
pub(crate) fn accepted_events(
    vault: &Path,
    ledger: &BTreeMap<String, crate::eventledger::LedgerEntry>,
) -> AcceptedEvents {
    use crate::eventaccept::{shape, Instance};
    let mut out = AcceptedEvents::default();
    for path in crate::approvals::sorted_md(&vault.join("archive")) {
        let Ok(text) = crate::pystr::read_text(&path) else { continue };
        let Ok((meta, _)) = crate::models::split_frontmatter(&text) else { continue };
        let kind = meta_text(Some(&meta), "kind").unwrap_or_default();
        let is_event_card = kind == "event-accept" || kind == "event-check";
        let field_is = |key: &str, want: &str| meta_text(Some(&meta), key).is_some_and(|v| v.trim() == want);
        if !field_is("type", "approval") || !field_is("status", "executed") {
            continue;
        }
        let card_id = meta_text(Some(&meta), "id").map(|id| id.trim().to_string()).filter(|id| crate::ids::is_id(id));
        if let Some(id) = &card_id {
            let executed = meta_text(Some(&meta), "executed_at")
                .and_then(|at| at.split_whitespace().next().and_then(|day| day.parse::<Date>().ok()));
            if let Some(day) = executed {
                out.executed_on.entry(id.clone()).or_insert(day);
            }
        }
        if !is_event_card {
            continue;
        }
        let Some(serde_yaml_ng::Value::Sequence(items)) = crate::yaml::get(&meta, "instances") else { continue };
        for item in items {
            let Some(instance) = item.as_mapping().and_then(Instance::from_yaml) else { continue };
            out.uids.insert(instance.uid.clone());
            if let Some(id) = &card_id {
                out.listed_by.entry(id.clone()).or_default().insert(instance.uid.clone());
            }
            let Some((first, last)) = shape(instance.start, instance.end).lane() else { continue };
            if out.lane.iter().all(|lane| lane.uid != instance.uid) {
                out.lane.push(LaneInstance { uid: instance.uid, title: instance.title, first, last });
            }
        }
    }
    for note in crate::commitments::load(vault).confirmed {
        if let (true, Some(uid)) = (note.kind == "event", note.source_uid) {
            out.uids.insert(uid);
        }
    }
    for entry in ledger.values().filter(|entry| !entry.declined) {
        let Some(carry) = &entry.carry else { continue };
        out.uids.insert(entry.uid.clone());
        let at = out.lane.iter().position(|lane| lane.uid == entry.uid);
        match (shape(carry.start, carry.end).lane(), at) {
            (Some((first, last)), Some(i)) => {
                out.lane[i].first = first;
                out.lane[i].last = last;
            }
            (Some((first, last)), None) => {
                out.lane.push(LaneInstance { uid: entry.uid.clone(), title: entry.title.clone(), first, last });
            }
            (None, Some(i)) => {
                out.lane.remove(i);
            }
            (None, None) => {}
        }
    }
    for entry in ledger.values().filter(|entry| entry.declined) {
        out.uids.remove(&entry.uid);
        out.lane.retain(|lane| lane.uid != entry.uid);
    }
    out.lane.sort_by(|a, b| (a.first, &a.title, &a.uid).cmp(&(b.first, &b.title, &b.uid)));
    out
}

/// The one place the vault is read for the page: notes, calendar snapshot, and the ranking and
/// today's takes computed from them. `state/calendar.md` is the snapshot the last runner wrote,
/// not a fetch — capacity here is only as fresh as the last run, which is what keeps this
/// function free of network access and file writes.
pub fn load(vault: &Path, today: Date) -> Loaded {
    load_with(vault, today, None)
}

/// [`load`] at a moment: the page's read of the vault under the deadline formula. `moment` is the
/// civil wall-clock the page displays; `None` (or a moment on another day) ranks as `load` always
/// has. `ranked` is the plan's order; the designation and `moved` read the pressure order.
pub fn load_at(vault: &Path, today: Date, preview: Option<&Window>, moment: Option<DateTime>) -> Loaded {
    let planning = load_planning(&vault.join("config").join("planning.yaml"));
    let mut unreadable = Vec::new();
    let notes = load_task_notes(&vault.join("tasks"), Some(&mut unreadable));
    let metas: BTreeMap<String, Mapping> =
        notes.iter().map(|(t, m)| (t.slug.clone(), m.clone())).collect();
    let mut tasks: Vec<Task> = notes.into_iter().map(|(t, _)| t).collect();
    apply_slice_default(&mut tasks, planning.slice_hours);
    let events = crate::calfeed::read_snapshot(&vault.join("state").join("calendar.md"))
        .into_values()
        .flatten()
        .collect();
    let current = WeekCalendar::for_vault(vault, events);
    let (cal, against) = match preview {
        Some(window) => (with_window(current.clone(), today, window), Some(current)),
        None => {
            let set = crate::commitments::load(vault);
            let base = crate::commitments::baseline(vault, &set, &current, today)
                .filter(|base| *base != current.window(today));
            let against = base.map(|(start, end)| current.clone().with_day_window(today, start, end));
            (current, against)
        }
    };
    let scored = rank(&tasks, today, &cal);
    let plan = plan_at(&tasks, today, &cal, moment);
    let ranked = plan.order.clone();
    let takes = designate_today_explained(&scored, today, &cal, Some(&planning));
    let moved = against
        .and_then(|base| crate::commitments::moved(&scored, today, &cal, &base, Some(&planning)));
    let accepted = accepted_events(vault, &crate::eventledger::load_ledger(vault, None));
    // Spec §2.1: `m` is cut to the minute before anything else, as `plan_at` cuts it.
    let moment = moment
        .filter(|m| m.date() == today)
        .map(|m| m.with().second(0).subsec_nanosecond(0).build().unwrap_or(m));
    Loaded { tasks, metas, unreadable, cal, planning, ranked, plan, moment, takes, moved, accepted }
}

/// A planning window per weekday (`DAY_KEYS` order), as `commitments::parse_window` returns it.
pub type Window = [Option<(jiff::civil::Time, jiff::civil::Time)>; 7];

/// `cal` with its whole planning window replaced by `window`: a weekday `window` leaves out gets
/// the template's `(day_start, day_end)`. Seven consecutive days from `today` cover every weekday.
fn with_window(mut cal: WeekCalendar, today: Date, window: &Window) -> WeekCalendar {
    let template = (cal.day_start, cal.day_end);
    for offset in 0..7 {
        let day = add_days(today, offset);
        let idx = crate::planning::DAY_KEYS
            .iter()
            .position(|k| *k == crate::planning::day_key(day))
            .unwrap_or(0);
        let (start, end) = window[idx].unwrap_or(template);
        cal = cal.with_day_window(day, start, end);
    }
    cal
}

/// [`load`], optionally under a proposed planning window (the `--window` preview, §6.4). Live
/// (`preview: None`), `moved` diffs today's plan against `commitments::baseline` — only when that
/// baseline differs from `cal.window(today)`. Under a preview, the day is computed under the
/// proposed window and `moved` diffs it against the **current** window. Both designations come
/// from the same ranked list. Writes nothing.
fn load_with(vault: &Path, today: Date, preview: Option<&Window>) -> Loaded {
    load_at(vault, today, preview, None)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NavCount {
    pub count: i64,
    pub hours: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NavCounts {
    pub today: NavCount,
    pub overdue: NavCount,
    pub week: NavCount,
    pub later: NavCount,
    pub undated: NavCount,
    pub all: NavCount,
    pub decisions: NavCount,
    pub good_to_know: NavCount,
    pub issues: NavCount,
    pub runs_warn: NavCount,
}

// Nav hours read like `render_today`'s must-do lines — one decimal, `2.8h` — not the two-decimal
// precision `capacity_breakdown` uses for the capacity sentence. GN 103's remaining hours are
// `3.1 * 0.9 = 2.79`; rounding each task before summing and rounding the sum agree here (`round1`
// of the raw sum), but the golden `week` bucket (2.79 + 2.5 = 5.29 → 5.3) only comes out right at
// one decimal — `round2` leaves it `5.29`, which is the display precision this bucket does not use.
fn count_of(tasks: &[&Task]) -> NavCount {
    // This toolchain's `Sum<&f64> for f64` returns `-0.0` over an empty iterator (not the `+0.0`
    // the identity element would suggest) — `nz` guards it the same way the named fields do.
    NavCount { count: tasks.len() as i64, hours: nz(round1(tasks.iter().map(|t| t.remaining_hours()).sum())) }
}

/// Horizon of a dated task relative to `today`: "overdue" (< today), "week" (today ..= today+6),
/// "later" (> today+6); undated tasks are their own bucket and are never dropped. With the page's
/// `moment`, a task due at or before it is "overdue" whatever its date (as `group_label` reads it);
/// with none, the horizon goes by date alone.
pub fn horizon(task: &Task, today: Date, moment: Option<DateTime>) -> &'static str {
    match task.due {
        None => "undated",
        Some(due) if moment.is_some_and(|m| due <= m) => "overdue",
        Some(due) => {
            let gap = days_between(due.date(), today);
            if gap < 0 {
                "overdue"
            } else if gap <= 6 {
                "week"
            } else {
                "later"
            }
        }
    }
}

/// The nav rail's counts and hours: dated tasks partitioned by [`horizon`], must-do (`today`),
/// everything active (`all`), and the four counters the caller passes straight through from other
/// pages' pending counts — `nav_counts` never reads approvals, info, issues, or runs itself.
pub fn nav_counts(
    l: &Loaded,
    today: Date,
    pending: i64,
    info_open: i64,
    issues_open: i64,
    runs_warn: i64,
) -> NavCounts {
    let (must, _) = partition_must_do(&l.ranked, today, &l.cal);
    let by = |h: &str| l.ranked.iter().filter(|t| horizon(t, today, l.moment) == h).collect::<Vec<_>>();
    NavCounts {
        today: count_of(&must.iter().collect::<Vec<_>>()),
        overdue: count_of(&by("overdue")),
        week: count_of(&by("week")),
        later: count_of(&by("later")),
        undated: count_of(&by("undated")),
        all: count_of(&l.ranked.iter().collect::<Vec<_>>()),
        decisions: NavCount { count: pending, hours: 0.0 },
        good_to_know: NavCount { count: info_open, hours: 0.0 },
        issues: NavCount { count: issues_open, hours: 0.0 },
        runs_warn: NavCount { count: runs_warn, hours: 0.0 },
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Topline {
    pub date: String,
    pub runway_days: f64,
    pub status_word: String,
    pub active: i64,
    pub generated_at: Option<String>,
    pub generated_by: Option<String>,
    pub engine_build: Option<String>,
}

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The page's masthead: today's date and runway, spelled the way the console shows it (`Fri 28
/// Aug`, never `today.md`'s `Friday, August 28`), plus who and when the last run finished — read
/// from `state/runs/`'s newest `end` record, never from a fresh run.
pub fn topline(vault: &Path, l: &Loaded, today: Date) -> Topline {
    let (generated_at, generated_by) = newest_end_record(vault)
        .map(|(ts, runner)| (Some(ts), Some(runner)))
        .unwrap_or((None, None));
    let rw = runway_days(&l.ranked, today, &l.cal);
    Topline {
        date: format!(
            "{} {} {}",
            WEEKDAYS[today.weekday().to_monday_zero_offset() as usize],
            today.day(),
            MONTHS[today.month() as usize - 1]
        ),
        runway_days: rw.round(),
        status_word: status_word(rw).to_string(),
        active: l.ranked.len() as i64,
        generated_at,
        generated_by,
        engine_build: crate::BUILD_SHA.map(str::to_string),
    }
}

/// `(ts as "%Y-%m-%d %H:%M" in the vault's zone, runner)` of the newest `end` record, if any.
fn newest_end_record(vault: &Path) -> Option<(String, String)> {
    let mut runs = crate::runs::Runs::new(vault);
    let mut best: Option<(String, String)> = None;
    for rec in runs.read(None) {
        if rec.get("phase").and_then(|v| v.as_str()) != Some("end") {
            continue;
        }
        let Some(ts) = rec.get("ts").and_then(|v| v.as_str()) else { continue };
        let runner = rec.get("runner").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if best.as_ref().map_or(true, |(b, _)| ts > b.as_str()) {
            best = Some((ts.to_string(), runner));
        }
    }
    best.map(|(ts, runner)| (local_stamp(vault, &ts), runner))
}

/// A journal/runs `ts` (`2026-09-01T20:55:12.345Z`) rendered as the page's `2026-09-01 20:55` in
/// the vault's time zone — the same zone `cli::local_now` uses, so the topline agrees with the
/// footer `today.md` carries.
pub fn local_stamp(vault: &Path, ts: &str) -> String {
    let tz = crate::cli::vault_zone(vault);
    match ts.parse::<jiff::Timestamp>() {
        Ok(t) => t.to_zoned(tz).strftime("%Y-%m-%d %H:%M").to_string(),
        Err(_) => ts.to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Verdict {
    pub runway_days: f64,
    pub word: String,
    pub headline: String,
    pub lede: String,
    pub must_hours: f64,
    pub capacity_hours: f64,
    pub template_hours: f64,
    pub calendar_hours: f64,
    pub active: i64,
    pub capacity_text: String,
    pub overflow_sentence: Option<String>,
}

/// The verdict card: one headline, one lede, the capacity sentence `render_today` also prints, and
/// the overflow warning when must-do work does not fit — verbatim from render.rs's `Must-do work
/// (…h) exceeds today's capacity (…h)` line (old lines 458–464), so the console and `today.md`
/// never say this two different ways. The fit test there is the RAW must-do sum against
/// `capacity`, not the rounded `must_hours` this struct reports — matching render.rs exactly,
/// including the one case they could differ: a sum that rounds down to equal capacity but was
/// fractionally over it. The lede and the overflow sentence spell that raw sum the same way
/// (`{must_raw:.1}`, render's own precision for remaining hours) — one card must never show two
/// different numbers for the same quantity. `status_word` reads the unrounded runway, exactly as
/// `topline` does, via the same [`crate::render::runway_days`]; only the `runway_days` field is
/// rounded.
pub fn verdict(l: &Loaded, today: Date) -> Verdict {
    let rw = runway_days(&l.ranked, today, &l.cal);
    let word = status_word(rw).to_string();
    let cap = capacity_breakdown(&l.cal, today);
    let (must_tasks, _) = partition_must_do(&l.ranked, today, &l.cal);
    // See `count_of`: an empty sum on this toolchain is `-0.0`, and this value both prints
    // (`must_text`) and is stored (`must_hours`) — guard it once, at the source.
    let must_raw: f64 = nz(must_tasks.iter().map(|t| t.remaining_hours()).sum());
    let must_text = format!("{must_raw:.1}");
    let fits = must_raw <= cap.capacity;
    let headline = if l.ranked.is_empty() {
        EMPTY_TEXT.active.to_string()
    } else if rw < 0.0 {
        format!("{} behind, and today {}.", days_phrase(-rw), if fits { "fits" } else { "doesn't fit" })
    } else {
        format!("{}, and today {}.", capitalise(&word), if fits { "fits" } else { "doesn't fit" })
    };
    let lede = format!("{must_text}h of must-do work against {}h of capacity.", py_float(cap.capacity));
    let overflow_sentence = (!fits).then(|| {
        format!(
            "⚠ Must-do work ({must_text}h) exceeds today's capacity ({}h). Something has to give — decide what, deliberately.",
            py_float(cap.capacity)
        )
    });
    Verdict {
        runway_days: rw.round(),
        word,
        headline,
        lede,
        must_hours: round1(must_raw),
        capacity_hours: cap.capacity,
        template_hours: cap.template,
        calendar_hours: cap.calendar,
        active: l.ranked.len() as i64,
        capacity_text: cap.text,
        overflow_sentence,
    }
}

fn days_phrase(days: f64) -> String {
    let n = days as i64;
    if n == 1 {
        "One day".into()
    } else {
        format!("{n} days")
    }
}

fn capitalise(word: &str) -> String {
    let mut c = word.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SpillItem {
    pub id: String,
    pub title: String,
    pub hours: f64,
    /// The deadline of a won't-fit item (T4b); always `None` until then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Meter {
    pub block_minutes: i64,
    pub fit_blocks: i64,
    pub spill_blocks: i64,
    pub capped: i64,
    pub spill_hours: f64,
    pub spill_items: Vec<SpillItem>,
    pub capacity_text: String,
    /// "If something has to give: ..." (T4b); always `None` until then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub give_text: Option<String>,
}

/// The day laid out in 30-minute blocks: how many today's capacity fits, how many must-do work
/// spills past it (capped at [`SPILL_CAP`], with `capped` counting the rest), and which tasks
/// account for the spill.
pub fn meter(l: &Loaded, today: Date) -> Meter {
    let (must, _) = partition_must_do(&l.ranked, today, &l.cal);
    let cap = capacity_breakdown(&l.cal, today);
    let must_h: f64 = must.iter().map(|t| t.remaining_hours()).sum();
    let fit = (cap.capacity * 2.0).floor() as i64;
    let spill = ((must_h * 2.0).ceil() as i64 - fit).max(0);
    let mut remaining = cap.capacity;
    // The walk's won't-fit items lead (spec §4), each with its deadline; today's first-fit spill of
    // the rest follows in rank order.
    let wont: Vec<(&Task, &crate::ranking::WontFit)> = l
        .plan
        .wont_fit
        .iter()
        .filter_map(|w| l.ranked.iter().find(|t| t.slug == w.slug).map(|t| (t, w)))
        .collect();
    let mut items: Vec<SpillItem> = wont
        .iter()
        .map(|(t, w)| SpillItem {
            id: note_id(l, &t.slug),
            title: t.title.clone(),
            hours: round1(t.remaining_hours()),
            deadline: Some(spill_deadline(l, &t.slug, w.deadline)),
        })
        .collect();
    for t in must.iter().filter(|t| !wont.iter().any(|(w, _)| w.slug == t.slug)) {
        if remaining >= t.remaining_hours() {
            remaining -= t.remaining_hours();
        } else {
            items.push(SpillItem { id: note_id(l, &t.slug), title: t.title.clone(), hours: round1(t.remaining_hours()), deadline: None });
        }
    }
    let give_text = give_text(l, &must, &wont);
    Meter {
        block_minutes: BLOCK_MINUTES,
        fit_blocks: fit,
        spill_blocks: spill.min(SPILL_CAP),
        capped: (spill - SPILL_CAP).max(0),
        spill_hours: round1((must_h - cap.capacity).max(0.0)),
        spill_items: items,
        capacity_text: cap.text,
        give_text,
    }
}

/// A spill item's deadline: `YYYY-MM-DDTHH:MM`, or the date alone when the note's `due` gave no
/// time (spec §7: never print an 11:59 pm the source did not give).
fn spill_deadline(l: &Loaded, slug: &str, deadline: DateTime) -> String {
    deadline.strftime(if is_bare_due(l, slug) { "%Y-%m-%d" } else { "%Y-%m-%dT%H:%M" }).to_string()
}

/// The note's raw `due` has no time part; the one test spill deadlines and row lines both use.
fn is_bare_due(l: &Loaded, slug: &str) -> bool {
    meta_text(l.metas.get(slug), "due").is_some_and(|d| !d.contains(':'))
}

/// When a deadline reads on the page: "11:59 pm", "Sat 8:30 am"; a bare date, "tonight" or "Sat".
fn deadline_words(l: &Loaded, slug: &str, deadline: DateTime, today: Date) -> String {
    let day = WEEKDAYS[deadline.date().weekday().to_monday_zero_offset() as usize];
    let (bare, later) = (is_bare_due(l, slug), deadline.date() != today);
    if bare {
        return if later { day.to_string() } else { "tonight".to_string() };
    }
    let time = format!("{}:{:02} {}", (deadline.hour() + 11) % 12 + 1, deadline.minute(), if deadline.hour() < 12 { "am" } else { "pm" });
    if later { format!("{day} {time}") } else { time }
}

/// A won't-fit row's line and its explanation (spec §7, from the walk's record at removal).
fn fit_lines(l: &Loaded, slug: &str, today: Date) -> (Option<String>, Option<String>) {
    let Some(w) = l.plan.wont_fit.iter().find(|w| w.slug == slug) else { return (None, None) };
    let when = deadline_words(l, slug, w.deadline, today);
    let lead = if is_bare_due(l, slug) { "by" } else { "before" };
    let depends = w.prefix.iter().filter(|s| is_placeholder(l, s)).count();
    let line = if is_placeholder(l, slug) {
        format!("May not fit {lead} {when} \u{b7} no time estimate yet")
    } else if depends > 0 && w.work_minutes <= w.available_minutes {
        format!("May not fit {lead} {when} \u{b7} depends on {depends} item{} with no time estimate yet", if depends == 1 { "" } else { "s" })
    } else {
        format!("Won't fit {lead} {when}")
    };
    // Work rounds up and time rounds down to the tenth (6 minutes), so the reason never reads as fitting.
    let work = format!("{:.1}h", ((w.work_minutes.max(0) + 5) / 6) as f64 / 10.0);
    let why = if w.work_minutes > w.available_minutes {
        format!("{work} left; you have {:.1}h before it's due.", (w.available_minutes.max(0) / 6) as f64 / 10.0)
    } else {
        let late = deadline_words(l, &w.overflower, w.overflow_deadline, today);
        format!("{work} left; doing it would leave other work due by {late} late.")
    };
    (Some(line), Some(why))
}

/// A note has no real time estimate yet: `effort_confidence: unset`, or no `effort_hours` key
/// (spec §3). `needs_enrichment` alone does not count. The one helper the meter and the row lines use.
pub(crate) fn is_placeholder(l: &Loaded, slug: &str) -> bool {
    l.metas.get(slug).is_some_and(|m| {
        meta_text(Some(m), "effort_confidence").as_deref() == Some("unset") || crate::yaml::get(m, "effort_hours").is_none()
    })
}

/// "A", "A and B", "A, B and C".
fn join_titles(titles: &[&str]) -> String {
    match titles {
        [] => String::new(),
        [one] => one.to_string(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// Spec §7's meter line: what has to give, and only when the walk named something. With a
/// placeholder in play (a `W` item or any item in a `W` item's prefix) the assurance that
/// everything else fits (and its pin clause) gives way to "This may not all fit". The assurance is
/// only for a single named item (spec §7's examples); with more than one the line is the naming alone.
fn give_text(l: &Loaded, must: &[Task], wont: &[(&Task, &crate::ranking::WontFit)]) -> Option<String> {
    if wont.is_empty() {
        return None;
    }
    let titles: Vec<&str> = wont.iter().map(|(t, _)| t.title.as_str()).collect();
    let hours: f64 = wont.iter().map(|(t, _)| t.remaining_hours()).sum();
    let mut text = format!("If something has to give: {} ({:.1}h).", join_titles(&titles), round1(hours));
    let mut slugs: Vec<&str> = wont.iter().flat_map(|(t, w)| std::iter::once(t.slug.as_str()).chain(w.prefix.iter().map(String::as_str))).collect();
    slugs.sort_unstable();
    slugs.dedup();
    let n = slugs.iter().filter(|s| is_placeholder(l, s)).count();
    let pinned: Vec<&str> = must.iter().filter(|t| t.rank_override.is_some()).map(|t| t.title.as_str()).collect();
    if n > 0 {
        let (noun, verb) = if n == 1 { ("item", "has") } else { ("items", "have") };
        text.push_str(&format!(" This may not all fit: {n} {noun} {verb} no time estimate yet"));
        if !pinned.is_empty() {
            let be = if pinned.len() == 1 { "isn't" } else { "aren't" };
            text.push_str(&format!(", and {}, which you pinned, {be} counted", join_titles(&pinned)));
        }
        text.push('.');
    } else if wont.len() == 1 || !pinned.is_empty() {
        // The assurance is for a single named item, or whenever a pin has to be named (Q8).
        text.push_str(" Everything else fits by its deadline");
        if !pinned.is_empty() {
            text.push_str(&format!(", not counting {}, which you pinned", join_titles(&pinned)));
        }
        text.push('.');
    }
    Some(text)
}

/// `round(x, 1)`, half to EVEN — matching `render::round2` one line's reasoning up a decimal
/// place, not half-away-from-zero. Both ties are reachable frontmatter (`0.5h @ 50%` remaining is
/// `0.25`; `2.5h @ 50%` is `1.25`), and half-away-from-zero disagreed with `render_today`'s own
/// `{:.1}` display of the same figure at both of them (`0.25` prints `0.2h left`, `1.25` prints
/// `1.2h left`) — the nav rail and `spill_items` must say the same thing `today.md` does.
fn round1(x: f64) -> f64 {
    (x * 10.0).round_ties_even() / 10.0
}

/// The note's opaque `id:`; the slug when a pre-S1 note has none.
fn note_id(l: &Loaded, slug: &str) -> String {
    l.metas
        .get(slug)
        .and_then(|m| crate::yaml::get(m, "id"))
        .and_then(crate::yaml::text)
        .unwrap_or_else(|| slug.to_string())
}

pub const OVERSIZED_HOURS: f64 = 6.0;

/// A pending `amend` proposal, exactly as `process_approvals` builds it (`approvals.rs`'s
/// `AmendmentEntry`) — the console badges rows and cards from the same shape the renderer reads,
/// never a second one. Task 7 is where this list gets loaded from `approvals/`; until then callers
/// pass `&[]`.
pub use crate::approvals::AmendmentEntry as PendingAmendment;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AmendBadge {
    pub fields: Vec<String>,
    pub proposal: String,
    pub urgency: String,
    pub age_days: i64,
    pub sentence: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub course: Option<String>,
    pub source_tag: String,
    pub due: Option<String>,
    pub due_short: Option<String>,
    pub start_by: Option<String>,
    pub slack_days: Option<f64>,
    pub overdue_start: bool,
    pub hours: f64,
    pub progress_pct: i64,
    pub importance: i64,
    pub importance_reason: Option<String>,
    pub effort_source: Option<String>,
    pub effort_confidence: Option<String>,
    pub status: String,
    pub judged: bool,
    pub oversized: bool,
    pub amend_badge: Option<AmendBadge>,
    pub flag_text: Option<String>,
    pub merge_text: Option<String>,
    pub conflict_text: Option<String>,
    /// "Won't fit before 11:59 pm" on a won't-fit row, "May not fit ..." with a placeholder in play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit_text: Option<String>,
    /// Why it won't fit, from the walk's record at removal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit_why: Option<String>,
    pub why: String,
    /// `"od"` (overdue start) / `"soon"` (due within 2 days) / `""` — the mockup's pip classes.
    pub urgency: String,
}

/// An object carries ⚑ when its `judgment:` block says more than `{migrated: true}`, or the
/// journal shows an `agent:*` record for it (S2 §7.8). `row` passes `&[]` until Task 8's
/// `note_detail` wires the journal.
pub fn is_judged(meta: &Mapping, records: &[crate::ledger::Record]) -> bool {
    if let Some(serde_yaml_ng::Value::Mapping(block)) = crate::yaml::get(meta, "judgment") {
        if block.keys().any(|k| crate::yaml::text(k).as_deref() != Some("migrated")) {
            return true;
        }
    }
    records.iter().any(|r| r.get("actor").and_then(|v| v.as_str()).is_some_and(|a| a.starts_with("agent:")))
}

/// The `created_by` of a card the mail pass wrote (`mail/text.rs`'s writers; `approvals.rs` keys
/// its mail rules on the same word).
const MAIL_CARD_CREATOR: &str = "mail";

fn meta_text(m: Option<&Mapping>, key: &str) -> Option<String> {
    m.and_then(|m| crate::yaml::get(m, key)).and_then(crate::yaml::text)
}

fn source_tag(meta: Option<&Mapping>) -> String {
    // The chip the mockup shows: the source_uid's prefix (`zybooks`, `vhl`, `gmail`, `bb`), else created_by, else "manual".
    if let Some(uid) = meta_text(meta, "source_uid") {
        if let Some((prefix, _)) = uid.split_once(':') {
            return prefix.to_string();
        }
    }
    meta_text(meta, "created_by").unwrap_or_else(|| "manual".to_string())
}

/// A change-set value into the words the badge sentence shows: `changes.due` on a real amend
/// proposal is a `{from, to}` mapping (`amend_card` reads the same shape), so a mapping value
/// renders its `to`; anything else — a bare scalar — renders itself.
fn amend_change_text(value: &serde_yaml_ng::Value) -> String {
    let target = match value {
        serde_yaml_ng::Value::Mapping(m) => crate::yaml::get(m, "to").cloned(),
        other => Some(other.clone()),
    };
    target
        .as_ref()
        .and_then(|v| crate::approvals::as_note_datetime(Some(v)).map(|d| short_date(d.date())).or_else(|| crate::yaml::text(v)))
        .unwrap_or_default()
}

fn amend_sentence(changes: &Mapping) -> String {
    // "a proposal would move due to 9/22" — from the change set, never the proposal's title.
    let mut parts = Vec::new();
    for (k, v) in changes {
        let key = crate::yaml::text(k).unwrap_or_default();
        parts.push(format!("{key} to {}", amend_change_text(v)));
    }
    format!("a proposal would move {}", parts.join(", "))
}

pub fn row(l: &Loaded, task: &Task, today: Date, amendments: &[PendingAmendment]) -> Row {
    let meta = l.metas.get(&task.slug);
    let why = crate::scheduling::start_by_explained(task, &l.cal, DEFAULT_BUFFER_DAYS);
    let slack = task.due.map(|_| slack_days(task, today, &l.cal, DEFAULT_BUFFER_DAYS));
    let rel = format!("tasks/{}.md", task.slug);
    let id = note_id(l, &task.slug);
    let badge = amendments
        .iter()
        .find(|a| a.target == rel || a.target == id || a.target == task.slug)
        .map(|a| AmendBadge {
            fields: a.changes.keys().filter_map(crate::yaml::text).collect(),
            proposal: a.proposal.clone(),
            urgency: a.urgency.clone(),
            age_days: a.age_days,
            sentence: amend_sentence(&a.changes),
        });
    let hours = round1(task.remaining_hours());
    let (fit_text, fit_why) = fit_lines(l, &task.slug, today);
    Row {
        id,
        slug: task.slug.clone(),
        title: task.title.clone(),
        course: task.course.clone(),
        source_tag: source_tag(meta),
        due: task.due.map(|d| d.strftime("%Y-%m-%dT%H:%M").to_string()),
        due_short: task.due.map(|d| short_date(d.date())),
        start_by: why.as_ref().map(|w| short_date(w.start_by)),
        slack_days: slack,
        overdue_start: slack.is_some_and(|s| s < 0.0),
        hours,
        progress_pct: task.progress,
        importance: task.importance,
        importance_reason: meta_text(meta, "importance_reason"),
        effort_source: meta_text(meta, "effort_source"),
        effort_confidence: meta_text(meta, "effort_confidence"),
        status: task.status.clone(),
        judged: meta.is_some_and(|m| is_judged(m, &[])),
        oversized: task.remaining_hours() > OVERSIZED_HOURS && meta_text(meta, "split_of").is_none(),
        amend_badge: badge,
        flag_text: None,
        merge_text: None,
        conflict_text: task.conflicts_with.as_ref().map(|c| format!("⚠ conflicts with {c}")),
        fit_text,
        fit_why,
        why: why
            .as_ref()
            .map(|w| {
                format!(
                    "start by {} — {}h of work needs {} working day{} at your {}h session cap, minus a {}-day buffer",
                    short_date(w.start_by),
                    py_float(round1(w.needed_hours)),
                    w.days_walked,
                    if w.days_walked == 1 { "" } else { "s" },
                    w.slice_cap.map(py_float).unwrap_or_else(|| "uncapped".into()),
                    w.buffer_days
                )
            })
            .unwrap_or_else(|| "no due date — never scheduled by deadline".to_string()),
        urgency: match slack {
            Some(s) if s < 0.0 => "od",
            Some(s) if s <= 2.0 => "soon",
            _ => "",
        }
        .to_string(),
    }
}

// flag_text/merge_text stay `None` in this plan: they are S3's markers and S3 has not run on
// Rust; the fields exist so the markup is not dead when it does (S2a contracts §5 decision 6).

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Group {
    pub label: String,
    pub count: i64,
    pub hours: f64,
    pub rows: Vec<Row>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AmendCard {
    pub target_title: String,
    pub due_move: Option<String>,
    pub stale: bool,
    pub proposal_path: String,
    pub age_days: i64,
    pub urgency: String,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MustDo {
    pub groups: Vec<Group>,
    pub total_count: i64,
    pub total_hours: f64,
    pub amendments: Vec<AmendCard>,
    pub empty_text: Option<String>,
}

/// Sort key for a row that is not the `m/d` text it displays: `start_by` text does not sort
/// chronologically across months (`"9/1" < "8/24"` as strings), so the real dates are recomputed
/// here, paired with each row while sorting, and discarded once the sort is done.
fn sort_key(l: &Loaded, task: &Task) -> (Option<Date>, Option<jiff::civil::DateTime>) {
    (crate::scheduling::start_by_explained(task, &l.cal, DEFAULT_BUFFER_DAYS).map(|w| w.start_by), task.due)
}

/// `None` sorts after any real date — an undated task (or one with no due date, hence no
/// start-by) belongs at the end of its group, not the front, matching the sort the previous
/// string-keyed design gave it via a `"~"` fallback (ASCII-greater than every digit).
fn cmp_none_last<T: Ord>(a: &Option<T>, b: &Option<T>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(x), Some(y)) => x.cmp(y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

/// Sort `(task, row)` pairs into `start_by, due` order and return just the rows.
///
/// Takes ownership of one already-paired sequence rather than a task slice and a row `Vec` sorted
/// against each other: two independently-managed sequences can silently disagree in length (a
/// `zip` truncates to the shorter, and the caller never sees it) in the one module whose stated
/// invariant is "never a silently shorter list" (F7/F14). A caller builds `paired` with a single
/// iterator over its tasks, producing each row and its sort key from the same `&Task` — there is
/// no second sequence left to come apart from the first.
fn sort_rows(l: &Loaded, paired: Vec<(&Task, Row)>) -> Vec<Row> {
    let mut keyed: Vec<_> = paired.into_iter().map(|(t, r)| (sort_key(l, t), r)).collect();
    keyed.sort_by(|(a, _), (b, _)| cmp_none_last(&a.0, &b.0).then_with(|| cmp_none_last(&a.1, &b.1)));
    keyed.into_iter().map(|(_, r)| r).collect()
}

fn group_label(task: &Task, today: Date, moment: Option<DateTime>) -> String {
    match task.due {
        None => "No due date".to_string(),
        Some(due) if moment.is_some_and(|m| due <= m) => "Overdue".into(),
        Some(due) => {
            let gap = days_between(due.date(), today);
            if gap < 0 {
                "Overdue".into()
            } else if gap == 0 {
                "Due today".into()
            } else if gap <= 6 {
                format!("Due {}", WEEKDAYS[due.date().weekday().to_monday_zero_offset() as usize])
            } else {
                "Later".into()
            }
        }
    }
}

pub fn must_do(vault: &Path, l: &Loaded, today: Date, amendments: &[PendingAmendment]) -> MustDo {
    let (must, _) = partition_must_do(&l.ranked, today, &l.cal);
    // `must` is already in rank order. With no moment, group boundaries follow first appearance and
    // rows are re-sorted per group below; with one, a group is a run of consecutive rows with one
    // label and rows keep rank order (spec §4, Q6). Each group's member list is a single
    // `Vec<(&Task, Row)>`, pushed one pair at a time from the same `task` this loop is already
    // holding — never two lists built separately and matched up after the fact.
    let mut labels: Vec<String> = Vec::new();
    let mut members: Vec<Vec<(&Task, Row)>> = Vec::new();
    for task in &must {
        let label = group_label(task, today, l.moment);
        let r = row(l, task, today, amendments);
        let found = match l.moment {
            Some(_) => labels.len().checked_sub(1).filter(|&i| labels[i] == label),
            None => labels.iter().position(|seen| *seen == label),
        };
        match found {
            Some(i) => members[i].push((task, r)),
            None => {
                labels.push(label);
                members.push(vec![(task, r)]);
            }
        }
    }
    let groups: Vec<Group> = labels
        .into_iter()
        .zip(members)
        .map(|(label, pairs)| {
            let rows = match l.moment {
                Some(_) => pairs.into_iter().map(|(_, r)| r).collect(),
                None => sort_rows(l, pairs),
            };
            let hours = nz(round1(rows.iter().map(|r| r.hours).sum()));
            Group { label, count: rows.len() as i64, hours, rows }
        })
        .collect();
    let cards =
        amendments.iter().filter(|a| a.urgency == "increases").map(|a| amend_card(vault, a)).collect::<Vec<_>>();
    let total_count = must.len() as i64;
    let total_hours = nz(round1(must.iter().map(|t| t.remaining_hours()).sum()));
    let empty_text = (must.is_empty() && cards.is_empty() && l.unreadable.is_empty()).then(|| EMPTY_TEXT.must_do.to_string());
    MustDo { groups, total_count, total_hours, amendments: cards, empty_text }
}

/// The PENDING AMENDMENT block, as data: reads the target note for its real title and due exactly
/// as `render::amendment_block` (render.rs:147–193) does — same `resolve_amend_target`,
/// `pystr::read_text`, `models::split_frontmatter` — and the same "before"/"stale" rule: the
/// change set's `due` is a `{from, to}` mapping, `before` is the target's real due (falling back
/// to `from` when the note is unreadable or has no due), and `stale` fires only when the note's
/// real due and the proposal's stated `from` both exist and disagree.
fn amend_card(vault: &Path, a: &PendingAmendment) -> AmendCard {
    let target = crate::approvals::resolve_amend_target(vault, Some(&serde_yaml_ng::Value::String(a.target.clone())));
    let (title, target_due) = target
        .and_then(|p| crate::pystr::read_text(&p).ok())
        .and_then(|t| crate::models::split_frontmatter(&t).ok())
        .map(|(m, _)| {
            (
                meta_text(Some(&m), "title").unwrap_or_else(|| a.title.clone()),
                crate::approvals::as_note_datetime(crate::yaml::get(&m, "due")),
            )
        })
        .unwrap_or((a.title.clone(), None));
    let (stated, after) = match crate::yaml::get(&a.changes, "due") {
        Some(serde_yaml_ng::Value::Mapping(due)) => (
            crate::approvals::as_note_datetime(crate::yaml::get(due, "from")),
            crate::approvals::as_note_datetime(crate::yaml::get(due, "to")),
        ),
        _ => (None, None),
    };
    let before = target_due.or(stated);
    let (due_move, stale) = match (before, after) {
        (Some(before), Some(after)) => {
            (Some(crate::render::due_move(before, after)), target_due.is_some() && stated.is_some() && target_due != stated)
        }
        _ => (None, false),
    };
    AmendCard {
        target_title: crate::render::one_line(&title),
        due_move,
        stale,
        proposal_path: format!("approvals/{}.md", a.proposal),
        age_days: a.age_days,
        urgency: a.urgency.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RankedList {
    pub horizon: String,
    pub count: i64,
    pub hours: f64,
    pub rows: Vec<Row>,
    pub unreadable: Vec<String>,
    pub empty_text: Option<String>,
}

pub fn ranked_list(l: &Loaded, today: Date, horizon_name: &str, amendments: &[PendingAmendment]) -> RankedList {
    let paired: Vec<(&Task, Row)> = l
        .ranked
        .iter()
        .filter(|t| horizon_name == "all" || horizon(t, today, l.moment) == horizon_name)
        .map(|t| (t, row(l, t, today, amendments)))
        .collect();
    let rows = sort_rows(l, paired);
    let unreadable = if horizon_name == "all" { l.unreadable.iter().map(|n| format!("tasks/{n}")).collect() } else { Vec::new() };
    let empty_text = (rows.is_empty() && unreadable.is_empty()).then(|| EMPTY_TEXT.list.to_string());
    RankedList {
        horizon: horizon_name.to_string(),
        count: rows.len() as i64,
        hours: round1(rows.iter().map(|r| r.hours).sum()),
        rows,
        unreadable,
        empty_text,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Commitment {
    pub name: String,
    pub hours: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecommendedRow {
    pub row: Row,
    pub take_hours: f64,
    pub of_hours: f64,
    pub why: String,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recommended {
    pub commitments: Vec<Commitment>,
    pub rows: Vec<RecommendedRow>,
    pub spare_hours: f64,
    pub empty_text: Option<String>,
}

pub fn recommended(l: &Loaded, today: Date) -> Recommended {
    let commitments: Vec<Commitment> =
        l.planning.recurring_for(today).into_iter().map(|r| Commitment { name: r.name.clone(), hours: round1(r.hours) }).collect();
    let rows: Vec<RecommendedRow> = l
        .takes
        .iter()
        .map(|t| RecommendedRow {
            row: row(l, &t.task, today, &[]),
            take_hours: t.hours,
            of_hours: round1(t.task.remaining_hours()),
            why: format!(
                "{}h in the {} free block (had {}h; {}h left after) — capped by {}",
                py_float(t.hours),
                ordinal(t.block_index + 1),
                py_float(t.block_before),
                py_float(t.block_after),
                t.capped_by
            ),
        })
        .collect();
    let (must, _) = partition_must_do(&l.ranked, today, &l.cal);
    let must_raw: f64 = must.iter().map(|t| t.remaining_hours()).sum();
    let spare = nz(round1((l.cal.capacity(today) - must_raw).max(0.0)));
    let empty_text = (rows.is_empty() && commitments.is_empty()).then(|| EMPTY_TEXT.recommended.to_string());
    Recommended { commitments, rows, spare_hours: spare, empty_text }
}

fn ordinal(n: usize) -> String {
    match n {
        1 => "first".into(),
        2 => "second".into(),
        3 => "third".into(),
        n => format!("{n}th"),
    }
}

/// `DateTime` as the console's block times: `"08:00"`, `"12:50"` — always today's, never a full
/// timestamp.
fn hm(t: DateTime) -> String {
    t.strftime("%H:%M").to_string()
}

/// Hours between two same-day timestamps, `round2`'d like `capacity_breakdown`'s own arithmetic.
/// `Span::get_seconds()` (jiff 0.2) reads one component of a *balanced* span, not a total — the
/// faithful op is `DateTime::duration_since` into a `SignedDuration`, then `as_secs_f64() / 3600`
/// (`weekcal::Block::hours` takes the mirror-image `duration_until`; both land on the same value).
fn hours_between(a: DateTime, b: DateTime) -> f64 {
    round2(b.duration_since(a).as_secs_f64() / 3600.0)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TakeView {
    pub title: String,
    pub hours: f64,
    pub of_hours: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayBlock {
    pub start: String,
    pub end: String,
    /// `"free"` / `"busy"` / `"class"`.
    pub kind: String,
    pub label: String,
    pub hours: f64,
    pub takes: Vec<TakeView>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TheDay {
    pub all_day: Vec<String>,
    /// Parallel to `all_day` (P17): `None` for a calendar entry, the uid for an accepted lane date,
    /// so the console can offer "Remove from my day". Empty, and absent from the JSON, when no
    /// accepted lane date covers the day.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub all_day_uids: Vec<Option<String>>,
    pub commitments: Vec<Commitment>,
    pub commitments_hours: f64,
    pub blocks: Vec<DayBlock>,
    pub open_hours: f64,
    pub empty_text: Option<String>,
}

/// The day laid out as one lane: free blocks (carrying today's takes), calendar busy time, commitment
/// blocks and the class gaps in the timetable — everything on the same timeline, in start order. A
/// recurring commitment (`planning.recurring`) spends the effort budget and renders in
/// `commitments`; it never appears as a block, because it spends the student's time, not a slot on
/// today's clock — a confirmed `commitments/` note is different: it IS a slot on today's clock, so
/// it draws one (§6.2). An all-day event never subtracts capacity (`weekcal::free_blocks` already
/// excludes it), so it surfaces only in `all_day`, read for display and nothing else.
pub fn the_day(l: &Loaded, today: Date) -> TheDay {
    let free = l.cal.free_blocks(today);
    let mut blocks: Vec<DayBlock> = free
        .iter()
        .enumerate()
        .map(|(i, b)| DayBlock {
            start: hm(b.start),
            end: hm(b.end),
            kind: "free".into(),
            label: "open".into(),
            hours: b.hours(),
            takes: l
                .takes
                .iter()
                .filter(|t| t.block_index == i)
                .map(|t| TakeView { title: t.task.title.clone(), hours: t.hours, of_hours: round1(t.task.remaining_hours()) })
                .collect(),
        })
        .collect();

    // §6.1/§6.3: every date-based use of day_start/day_end goes through `window(day)`, which
    // falls back to the template's when there is no confirmed planning day.
    let (window_start, window_end) = l.cal.window(today);
    let day_start = today.to_datetime(window_start);
    let day_end = today.to_datetime(window_end);

    // Each confirmed commitment span active today draws its own block (§6.2) — `kind: "class"`
    // for a class or lab, `"busy"` otherwise, `label` the note's title — clamped to the window and
    // dropped if wholly outside it. Two ranges are kept, but only for a span that IS drawn: a span
    // wholly outside the window `continue`s before either is recorded, so a Google event mirroring
    // an out-of-window commitment still shows (NEW-1) rather than being silently dropped by a
    // commitment that itself left no trace. `commitment_raw` (the UNCLAMPED span) matches a Google
    // event, which is never clamped either (I1: a class that straddles the window — the normal
    // case, since confirmed commitments come from Google series — must still de-duplicate against
    // its own event, which sits at the unclamped time); `commitment_drawn` (the clamped, drawn
    // range) matches a template class-gap block covering the identical span (M1).
    let mut commitment_raw: Vec<(DateTime, DateTime)> = Vec::new();
    let mut commitment_drawn: Vec<(DateTime, DateTime)> = Vec::new();
    for (start, end, span) in l.cal.spans_on(today) {
        let clamped_start = start.max(day_start);
        let clamped_end = end.min(day_end);
        if clamped_start >= clamped_end {
            continue; // wholly outside window(today): not drawn (R15), and no trace kept either
        }
        commitment_raw.push((start, end));
        let kind = if span.kind == "class" || span.kind == "lab" { "class" } else { "busy" };
        blocks.push(DayBlock { start: hm(clamped_start), end: hm(clamped_end), kind: kind.into(), label: span.title.clone(), hours: hours_between(clamped_start, clamped_end), takes: Vec::new() });
        commitment_drawn.push((clamped_start, clamped_end));
    }

    let mut all_day = Vec::new();
    for e in l.cal.events_on(today) {
        if e.all_day {
            all_day.push(e.title.clone());
        } else if !commitment_raw.iter().any(|(s, en)| *s == e.start && *en == e.end) {
            // A Google event identical to a commitment's own (unclamped) span is drawn once — the
            // commitment's own block above, not this one (R15, I1).
            blocks.push(DayBlock { start: hm(e.start), end: hm(e.end), kind: "busy".into(), label: e.title.clone(), hours: hours_between(e.start, e.end), takes: Vec::new() });
        }
    }
    // An accepted all-day, multi-day or zero-length event has no commitment (P4, PQ2): it is drawn
    // here on each day it covers, after the calendar's own entries, and never touches capacity.
    // `all_day_uids` names each accepted lane date so the console can offer to remove it (P17); a
    // calendar entry is `None`. With no lane date today it stays empty.
    let calendar_entries = all_day.len();
    let mut all_day_uids: Vec<Option<String>> = Vec::new();
    for e in l.accepted.lane.iter().filter(|e| e.first <= today && today <= e.last) {
        all_day.push(e.title.clone());
        all_day_uids.push(Some(e.uid.clone()));
    }
    if !all_day_uids.is_empty() {
        all_day_uids.splice(0..0, std::iter::repeat_n(None, calendar_entries));
    }
    // Classes are the gaps between the TEMPLATE's classes alone inside the day window —
    // `template_only_blocks` (weekcal.rs) has no commitment span folded in, so a confirmed club
    // is never mistaken for a class gap here (R15); the commitment spans draw their own blocks
    // above instead. A gap that exactly matches a commitment's own (clamped) span is dropped too
    // (M1, controller ruling): a class listed in both `week_template.yaml` and `commitments/` with
    // an equal span draws once, from the commitment, since it carries the title; an unequal span
    // draws both.
    let template = l.cal.template_only_blocks(today);
    let mut cursor = day_start;
    for b in &template {
        if b.start > cursor && !commitment_drawn.iter().any(|(s, e)| *s == cursor && *e == b.start) {
            blocks.push(DayBlock { start: hm(cursor), end: hm(b.start), kind: "class".into(), label: "class".into(), hours: hours_between(cursor, b.start), takes: Vec::new() });
        }
        cursor = b.end;
    }
    if cursor < day_end && !commitment_drawn.iter().any(|(s, e)| *s == cursor && *e == day_end) {
        blocks.push(DayBlock { start: hm(cursor), end: hm(day_end), kind: "class".into(), label: "class".into(), hours: hours_between(cursor, day_end), takes: Vec::new() });
    }
    blocks.sort_by(|a, b| a.start.cmp(&b.start).then(a.end.cmp(&b.end)));
    let commitments: Vec<Commitment> =
        l.planning.recurring_for(today).into_iter().map(|r| Commitment { name: r.name.clone(), hours: round1(r.hours) }).collect();
    let committed = nz(round1(commitments.iter().map(|c| c.hours).sum()));
    let empty_text = free.is_empty().then(|| EMPTY_TEXT.the_day.to_string());
    let open_hours = round1(l.cal.capacity(today) - committed);
    TheDay { all_day, all_day_uids, commitments, commitments_hours: committed, blocks, open_hours: nz(open_hours.max(0.0)), empty_text }
}

/// One calendar event on a day after today (F-08, v0.4.3 D1): `date` is the day it is listed on,
/// `start`/`end` its `"HH:MM"` as [`the_day`]'s busy blocks carry them (`"00:00"` for all-day).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CalendarEventRow {
    pub date: String,
    pub start: String,
    pub end: String,
    pub title: String,
    pub all_day: bool,
}

/// The snapshot's events on each day after `today`, to the snapshot's end: an event starts before
/// its fetch day plus `calfeed::HORIZON_DAYS`, and the fetch is never after today, so
/// `today+1 ..= today+HORIZON_DAYS-1` holds every later day that has one. Each day *d* keeps
/// [`the_day`]'s rule: `events_on(d)` (an all-day event on every day it covers), less a timed
/// event with exactly the unclamped span of a commitment active on *d* whose span reaches into
/// `window(d)`; a commitment wholly outside the window hides nothing (NEW-1).
pub fn calendar_events(l: &Loaded, today: Date) -> Vec<CalendarEventRow> {
    let mut rows = Vec::new();
    for offset in 1..crate::calfeed::HORIZON_DAYS {
        let day = add_days(today, offset);
        let (window_start, window_end) = l.cal.window(day);
        let (day_start, day_end) = (day.to_datetime(window_start), day.to_datetime(window_end));
        let drawn: Vec<(DateTime, DateTime)> = l
            .cal
            .spans_on(day)
            .into_iter()
            .filter(|(start, end, _)| (*start).max(day_start) < (*end).min(day_end))
            .map(|(start, end, _)| (start, end))
            .collect();
        for e in l.cal.events_on(day) {
            if !e.all_day && drawn.iter().any(|(s, en)| *s == e.start && *en == e.end) {
                continue;
            }
            rows.push(CalendarEventRow { date: day.to_string(), start: hm(e.start), end: hm(e.end), title: e.title.clone(), all_day: e.all_day });
        }
    }
    rows
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bucket {
    pub date: String,
    pub weekday: String,
    pub hours: f64,
    pub items: i64,
    pub weekend: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ahead {
    pub buckets: Vec<Bucket>,
    pub peak: Bucket,
    pub clear_days: Vec<String>,
    pub undated_hours: f64,
    pub takeaway: String,
}

/// A fortnight of dated work, `today ..= today+13`, bucketed by the day it lands on: overdue work
/// lands on `today` (it is already late, not spread across the days it missed), everything else on
/// its own due date. A due date past the fortnight is simply outside every bucket — not folded into
/// the last one and not counted as undated, which is its own separate total (`undated_hours`).
pub fn ahead(l: &Loaded, today: Date) -> Ahead {
    let mut buckets: Vec<Bucket> = (0..14)
        .map(|i| {
            let d = add_days(today, i);
            Bucket {
                date: d.to_string(),
                weekday: WEEKDAYS[d.weekday().to_monday_zero_offset() as usize].into(),
                hours: 0.0,
                items: 0,
                weekend: d.weekday().to_monday_zero_offset() >= 5,
            }
        })
        .collect();
    let mut undated = 0.0;
    for t in &l.ranked {
        match t.due {
            None => undated += t.remaining_hours(),
            Some(due) => {
                let day = if due.date() < today { today } else { due.date() };
                let i = days_between(day, today);
                if (0..14).contains(&i) {
                    buckets[i as usize].hours += t.remaining_hours();
                    buckets[i as usize].items += 1;
                }
            }
        }
    }
    for b in &mut buckets {
        b.hours = nz(round1(b.hours));
    }
    let peak = buckets
        .iter()
        .fold(None::<&Bucket>, |best, b| match best { Some(p) if p.hours >= b.hours => Some(p), _ => Some(b) })
        .cloned()
        .unwrap();
    let clear_days: Vec<String> = buckets.iter().filter(|b| b.hours == 0.0).map(|b| b.date.clone()).collect();
    let takeaway = if peak.hours == 0.0 {
        "Nothing due in the next fortnight.".to_string()
    } else {
        let pd: Date = peak.date.parse().unwrap_or(today);
        format!(
            "{} {} {} is the wall — {}h across {} item{}, the heaviest day in a fortnight. {} clear day{}.",
            WEEKDAYS[pd.weekday().to_monday_zero_offset() as usize],
            pd.day(),
            MONTHS[pd.month() as usize - 1],
            py_float(peak.hours),
            peak.items,
            if peak.items == 1 { "" } else { "s" },
            clear_days.len(),
            if clear_days.len() == 1 { "" } else { "s" }
        )
    };
    Ahead { buckets, peak, clear_days, undated_hours: nz(round1(undated)), takeaway }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComingUp {
    pub uid: String,
    pub title: String,
    pub start: String,
    pub when: String,
    pub location: String,
    pub organizer: String,
    /// The student accepted this event (P8). Absent from the JSON when false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepted: bool,
    /// Why it is accepted, for an event the student answered through its series (PQ3): "Accepted ·
    /// from your answer to the series on Thu 9/24". Absent from the JSON when none, and for a uid
    /// its own `from:` card lists (it was answered on that card).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<String>,
}

/// The next five relevant events, read the same way `cli::run`'s events step assembles them for
/// `render::coming_up` (`cli.rs:352-362`): the roster and its verdict ledger, filtered to what's
/// still relevant, converted into `render::ComingUpEvent` — `start()` read before the `String`
/// fields move out of `DiscoveredEvent` — then trimmed to the picks `render::upcoming` makes for
/// `today.md`, so the console never shows a different five than the page does.
pub fn coming_up(vault: &Path, today: Date, now: DateTime) -> Vec<ComingUp> {
    let roster = crate::eventroster::read_roster(&vault.join("state").join("events.md"));
    let ledger = crate::eventledger::load_ledger(vault, None);
    let events: Vec<crate::render::ComingUpEvent> = crate::eventroster::relevant_events(&roster, &ledger)
        .into_iter()
        .map(|e| {
            let start = e.start();
            crate::render::ComingUpEvent { uid: e.uid, title: e.title, start, location: e.location, organizer: e.organizer }
        })
        .collect();
    let accepted = accepted_events(vault, &ledger);
    crate::render::upcoming(&events, today, Some(now))
        .into_iter()
        .map(|e| ComingUp {
            accepted: accepted.uids.contains(&e.uid),
            provenance: provenance(&accepted, &ledger, &e.uid),
            when: format!("{} {} {}", WEEKDAYS[e.start.date().weekday().to_monday_zero_offset() as usize], short_date(e.start.date()), hm(e.start)),
            start: e.start.strftime("%Y-%m-%dT%H:%M").to_string(),
            uid: e.uid,
            title: e.title,
            location: e.location,
            organizer: e.organizer,
        })
        .collect()
}

/// The label for a uid the carry accepted (PQ3): "Accepted · from your answer to the series on
/// <Ddd> <M/D>", the same day format as `when`. It drops " on …" when the card or its `executed_at`
/// cannot be read. `None` for a uid with no carry line, and for one its `from:` card lists itself
/// (PQ5 (b2): it was answered on that card, and a move gave it the carry line).
fn provenance(
    accepted: &AcceptedEvents,
    ledger: &BTreeMap<String, crate::eventledger::LedgerEntry>,
    uid: &str,
) -> Option<String> {
    let entry = ledger.get(uid).filter(|entry| !entry.declined)?;
    let carry = entry.carry.as_ref()?;
    if accepted.listed_by.get(&carry.from).is_some_and(|uids| uids.contains(uid)) {
        return None;
    }
    let label = "Accepted · from your answer to the series";
    Some(match accepted.executed_on.get(&carry.from) {
        Some(day) => format!(
            "{label} on {} {}",
            WEEKDAYS[day.weekday().to_monday_zero_offset() as usize],
            short_date(*day)
        ),
        None => label.to_string(),
    })
}

/// The named empty states (S2 §9.6). One place; the page renders these strings, never its own.
pub struct EmptyText {
    pub active: &'static str,
    pub must_do: &'static str,
    pub recommended: &'static str,
    pub list: &'static str,
    pub the_day: &'static str,
    pub decisions: &'static str,
    pub info: &'static str,
    pub issues: &'static str,
    pub runs: &'static str,
    pub coming_up: &'static str,
    pub closed: &'static str,
    pub gauge: &'static str,
    pub offline: &'static str,
}
pub const EMPTY_TEXT: EmptyText = EmptyText {
    active: "Nothing active.",
    must_do: "Nothing is at risk today.",
    recommended: "No spare capacity today.",
    list: "Nothing here.",
    the_day: "No free block today.",
    decisions: "Queue clear — nothing waiting on you.",
    info: "Nothing to know right now.",
    issues: "No open issues.",
    runs: "No run recorded in the last 24 hours.",
    coming_up: "No events coming up.",
    closed: "Nothing closed this week.",
    gauge: "no history yet — the gauge fills from the next run",
    offline: "The engine did not answer — the page is as of the last state it returned.",
};

/// The strings `console.js` renders verbatim for the three sections whose data is a bare `Vec`
/// with no per-region `empty_text` field (S2 §9.6: the page renders these, never its own).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Texts {
    pub coming_up: &'static str,
    pub info: &'static str,
    pub closed: &'static str,
    pub offline: &'static str,
}

// -------------------------------------------------------------------------------------------
// The read-only approvals scan and the rails (console spec §4.4-§4.7): decisions,
// good_to_know, issues_panel, closed_within, runs_panel, gauge.
// -------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Card {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub kind: String,
    pub source_uid: Option<String>,
    pub first_proposed_at: Option<String>,
    pub age_days: i64,
    pub urgency: Option<String>,
    pub why: String,
    pub expires: Option<String>,
    pub snooze_until: Option<String>,
    pub target: Option<String>,
    pub changes: serde_json::Value,
    /// A mail card's sender as its card writer wrote it, `Name <address>` or the address alone
    /// (email spec D21, §5.2). These three keys are read as literals, untrusted text the page renders
    /// only through `h()`, and only on a card whose `created_by` is `mail` (Gmail D15: any other
    /// card never names a sender). On a card without one, the key is left out, never `null`, so such
    /// a card serializes as it did before (T15.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The mail's day, `YYYY-MM-DD` (D21).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_date: Option<String>,
    /// The verbatim quote the claim rests on (D9, §5.2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApprovalsRead {
    pub cards: Vec<Card>,
    pub pending: i64,
    pub oldest_days: i64,
    pub awaiting_calendar: i64,
    pub snoozed: i64,
    pub events_in_digest: i64,
    pub amendments: Vec<PendingAmendment>,
}

/// A note's date-valued field, for *display* only — `expires`/`snooze_until` text on a [`Card`].
/// [`read_approvals`] never uses this for a classification decision; it calls
/// `approvals::as_date` there instead, because that is what `transition_note` itself calls.
fn note_date(meta: &Mapping, key: &str) -> Option<Date> {
    crate::approvals::as_note_datetime(crate::yaml::get(meta, key)).map(|d| d.date())
}

fn first_paragraph(body: &str) -> String {
    // The card's `why`: the first non-empty, non-heading paragraph of the proposal's body, on one line.
    body.split("\n\n")
        .map(str::trim)
        .find(|p| !p.is_empty() && !p.starts_with('#') && !p.starts_with("```") && !p.starts_with("- ["))
        .map(crate::render::one_line)
        .unwrap_or_default()
}

/// Read-only twin of `process_approvals`' classification (`approvals.rs:1161-1345`,
/// `transition_note`). Same folder, same `type: approval` filter, same status words — and no
/// transitions, no archiving, no writes: a note the pass would wake, expire or leave alone is
/// only ever read as what the pass *would* leave it as; nothing here calls `write_literals`,
/// `delete` or `expand_digest`.
///
/// Three places this deliberately does not read like a naive port, each pinned to the pass by
/// line number (console plan 1, Task 7, controller rulings R15-R18):
///
/// * **R15 — snoozed** (approvals.rs:1247-1268). `transition_note` wakes a `snoozed` note in
///   place — rewrites `status` to `pending` on disk — the moment its `snooze_until` parses and is
///   `<= today`, then falls through and processes the rest of the function as `pending` in the
///   same call. So here: `snooze_until <= today` counts as pending (a card, `pending`, `oldest`,
///   an `AmendmentEntry` if `kind: amend`); `snooze_until > today` is `snoozed` (deferred); an
///   absent or unparseable date is neither — the pass only warns (`"snoozed without
///   snooze_until"` / `"bad snooze_until"`) and leaves the note exactly as it was, so the read
///   model counts it nowhere either.
/// * **R16 — expired** (approvals.rs:1270-1292). The pass archives a pending note the instant its
///   `expires` parses and is `< today`. The read model excludes that note entirely — showing a
///   card for a note that will be gone after the next `rank` would be a lie by the time Quinn
///   reads it. An unparseable-but-present `expires` only warns there (`"bad expires"`) and the
///   note stays pending; so it does here.
/// * **R17/R18 — oldest and the digest** (approvals.rs:1296-1335). `events_in_digest` accumulates
///   `proposal_weight` (the digest's `events:` payload count, never 1) and the digest never
///   becomes a `Card` — a batch UI is a header count, not a row. But `oldest` is the minimum
///   `first_proposed_at` (falling back to `proposed_at`) over **every** pending note, digests
///   included; a first sketch that `continue`d past a digest before touching `oldest` would let
///   the single oldest proposal in the vault hide behind a `continue`. `tests/fixtures/vault-full`
///   carries no digest note — `emit_digest` only creates one *during* a `rank` run, from the
///   roster — so `events_in_digest` is `0` reading the pristine fixture, never the golden page's
///   post-`rank` `3`.
pub fn read_approvals(vault: &Path, today: Date) -> ApprovalsRead {
    let mut out = ApprovalsRead {
        cards: Vec::new(),
        pending: 0,
        oldest_days: 0,
        awaiting_calendar: 0,
        snoozed: 0,
        events_in_digest: 0,
        amendments: Vec::new(),
    };
    let folder = vault.join("approvals");
    let Ok(rd) = std::fs::read_dir(&folder) else { return out };
    let mut paths: Vec<_> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    paths.sort();
    let mut oldest: Option<Date> = None;

    for path in paths {
        let Ok(text) = crate::pystr::read_text(&path) else { continue };
        let Ok((meta, body)) = crate::models::split_frontmatter(&text) else { continue };
        if meta_text(Some(&meta), "type").as_deref() != Some("approval") {
            continue;
        }
        let mut status = meta_text(Some(&meta), "status").unwrap_or_default();
        let kind = meta_text(Some(&meta), "kind").unwrap_or_default();
        let slug = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();

        // R15: wake a past-due snooze in place, in memory only.
        if status == "snoozed" {
            match crate::approvals::as_date(crate::yaml::get(&meta, "snooze_until")) {
                Some(wake) if wake <= today => status = "pending".to_string(),
                Some(_) => {
                    out.snoozed += 1;
                    continue;
                }
                None => continue, // absent or unparseable: the pass warns and leaves it be
            }
        }

        if status == "approved" {
            if kind == "calendar-event" {
                out.awaiting_calendar += 1;
            }
            continue;
        }
        if status != "pending" {
            continue; // executed/rejected/refused/expired notes settle out of approvals/ already
        }

        // R16: a parsed, past `expires` is what the pass would archive next run.
        if let Some(expires) = crate::approvals::as_date(crate::yaml::get(&meta, "expires")) {
            if expires < today {
                continue;
            }
        }

        let first = crate::approvals::as_date(crate::yaml::get(&meta, "first_proposed_at"))
            .or_else(|| crate::approvals::as_date(crate::yaml::get(&meta, "proposed_at")));

        if kind == "events-digest" {
            out.events_in_digest += crate::approvals::proposal_weight(&meta);
        } else {
            out.pending += 1;
        }
        // R17: every pending note's `first` feeds `oldest`, digests included.
        if let Some(f) = first {
            oldest = Some(oldest.map_or(f, |o| o.min(f)));
        }

        let age_days = first.map(|f| days_between(today, f).max(0)).unwrap_or(0);
        let urgency = (kind == "amend").then(|| crate::approvals::derive_urgency(&meta));

        if kind == "amend" {
            let changes = match crate::yaml::get(&meta, "changes") {
                Some(serde_yaml_ng::Value::Mapping(m)) => m.clone(),
                _ => Mapping::new(),
            };
            // approvals.rs:1317-1320 — title falls back to the file stem when absent or blank.
            let title = match crate::yaml::get(&meta, "title") {
                Some(v) if crate::pystr::yaml_truthy(v) => crate::pystr::yaml_str(v),
                _ => slug.clone(),
            };
            out.amendments.push(PendingAmendment {
                target: meta_text(Some(&meta), "target").unwrap_or_default(),
                title,
                urgency: urgency.clone().unwrap_or_default(),
                proposal: slug.clone(),
                changes,
                age_days,
            });
        }

        if kind != "events-digest" {
            // Gmail D15, email D21: only a card the mail pass wrote names a sender, a day and a quote;
            // any other card's top-level keys of those names are never read (spec 6.1's Q2 marker).
            let by_mail = meta_text(Some(&meta), "created_by").as_deref() == Some(MAIL_CARD_CREATOR);
            let mail_text = |key: &str| by_mail.then(|| meta_text(Some(&meta), key)).flatten();
            // R18: the digest is a header count, never a row — one batch UI must never smuggle a
            // second card past the "one proposal, one decision" budget rule it already owns.
            out.cards.push(Card {
                id: meta_text(Some(&meta), "id").unwrap_or_else(|| slug.clone()),
                slug: slug.clone(),
                title: meta_text(Some(&meta), "title").unwrap_or_default(),
                kind: kind.clone(),
                source_uid: meta_text(Some(&meta), "source_uid"),
                first_proposed_at: first.map(|d| d.to_string()),
                age_days,
                urgency,
                why: first_paragraph(&body),
                expires: note_date(&meta, "expires").map(|d| d.to_string()),
                snooze_until: note_date(&meta, "snooze_until").map(|d| d.to_string()),
                target: meta_text(Some(&meta), "target"),
                changes: crate::yaml::get(&meta, "changes")
                    .map(crate::yaml::to_json)
                    .unwrap_or(serde_json::Value::Null),
                from: mail_text("from"),
                mail_date: mail_text("mail_date"),
                evidence: mail_text("evidence"),
            });
        }
    }

    out.oldest_days = oldest.map(|o| days_between(today, o).max(0)).unwrap_or(0);
    out.cards.sort_by(|a, b| a.first_proposed_at.cmp(&b.first_proposed_at).then(a.slug.cmp(&b.slug)));
    out
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Decisions {
    pub cards: Vec<Card>,
    pub pending: i64,
    pub oldest_days: i64,
    pub budget_total: i64,
    pub budget_used: i64,
    pub budget_remaining: i64,
    pub deferred: i64,
    pub awaiting_calendar: i64,
    pub events_in_digest: i64,
    /// The neutral/decreasing amendments the deck does not show as a card — `must_do` only ever
    /// cards an `increases` amendment (`amendments.iter().filter(|a| a.urgency == "increases")`),
    /// so this is the count of the rest, kept so the page can still say "N more waiting quietly"
    /// instead of pretending they do not exist.
    pub hidden_amendments: i64,
    pub empty_text: Option<String>,
}

/// Controller ruling R19 (console plan 1, Task 7 fix 1): `empty_text` fires only when there is
/// truly nothing waiting on Quinn — `ar.cards.is_empty()` alone is not enough, because a pending
/// `events-digest` never becomes a card (it is a header count, `events_in_digest`) yet is still N
/// decisions by CLAUDE.md's own rule ("one proposal = one decision... an events-digest counts its
/// event count, not 1"). Showing "Queue clear — nothing waiting on you." beside
/// `events_in_digest: 3` would have the page contradict itself in the same breath, so the empty
/// state requires both `cards` and `events_in_digest` to be empty.
pub fn decisions(vault: &Path, today: Date, ar: &ApprovalsRead, planning: &PlanningConfig) -> Decisions {
    let used = crate::approvals::count_proposals_created(vault, today);
    let hidden = ar.amendments.iter().filter(|a| a.urgency != "increases").count() as i64;
    Decisions {
        cards: ar.cards.clone(),
        pending: ar.pending,
        oldest_days: ar.oldest_days,
        budget_total: planning.daily_approval_budget,
        budget_used: used,
        budget_remaining: (planning.daily_approval_budget - used).max(0),
        deferred: ar.snoozed,
        awaiting_calendar: ar.awaiting_calendar,
        events_in_digest: ar.events_in_digest,
        hidden_amendments: hidden,
        empty_text: (ar.cards.is_empty() && ar.events_in_digest == 0).then(|| EMPTY_TEXT.decisions.to_string()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InfoItem {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub close_key: Option<String>,
    pub expires: Option<String>,
    pub opened_at: Option<String>,
    pub path: String,
}

/// Whether an open `info/` item is a source issue (plan 3.5): it lives in the Issues panel, not here.
fn is_source_item(m: &Mapping) -> bool {
    crate::source_issues::is_source_issue(
        &meta_text(Some(m), "kind").unwrap_or_default(),
        &meta_text(Some(m), "close_key").unwrap_or_default(),
    )
}

pub fn good_to_know(vault: &Path) -> Vec<InfoItem> {
    crate::info::list_info(vault)
        .iter()
        .filter(|m| !is_source_item(m))
        .map(|m| InfoItem {
            id: meta_text(Some(m), "id").unwrap_or_default(),
            title: meta_text(Some(m), "title").unwrap_or_default(),
            kind: meta_text(Some(m), "kind").unwrap_or_default(),
            close_key: meta_text(Some(m), "close_key"),
            expires: meta_text(Some(m), "expires"),
            opened_at: meta_text(Some(m), "opened_at"),
            path: meta_text(Some(m), "path").unwrap_or_default(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IssueRow {
    pub id: String,
    pub title: String,
    pub categories: Vec<String>,
    pub target: Option<String>,
    pub opened_at: Option<String>,
    pub path: String,
}
/// One source in trouble (L7, plan 3.5): an open `heads-up` for which `source_issues::is_source_issue`
/// holds. `text` is the note body's first non-blank line, read from the note, never computed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SourceIssueRow {
    pub id: String,
    pub title: String,
    pub text: String,
    pub since: Option<String>,
    pub close_key: Option<String>,
    pub path: String,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IssuesPanel {
    pub open_count: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceIssueRow>,
    pub rows: Vec<IssueRow>,
    pub empty_text: Option<String>,
}

/// The first non-blank line of a note's body, or `""` when it has none or cannot be read.
fn first_body_line(vault: &Path, rel_path: &str) -> String {
    let Ok(text) = crate::pystr::read_text(&vault.join(rel_path)) else { return String::new() };
    let Ok((_, body)) = crate::models::split_frontmatter(&text) else { return String::new() };
    body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default().to_string()
}

pub fn issues_panel(vault: &Path) -> IssuesPanel {
    let sources: Vec<SourceIssueRow> = crate::info::list_info(vault)
        .iter()
        .filter(|m| is_source_item(m))
        .map(|m| {
            let path = meta_text(Some(m), "path").unwrap_or_default();
            SourceIssueRow {
                id: meta_text(Some(m), "id").unwrap_or_default(),
                title: meta_text(Some(m), "title").unwrap_or_default(),
                text: first_body_line(vault, &path),
                since: meta_text(Some(m), "opened_at"),
                close_key: meta_text(Some(m), "close_key"),
                path,
            }
        })
        .collect();
    let rows: Vec<IssueRow> = crate::issues::list_issues(vault, true)
        .iter()
        .map(|m| IssueRow {
            id: meta_text(Some(m), "id").unwrap_or_default(),
            title: meta_text(Some(m), "title").unwrap_or_default(),
            categories: match crate::yaml::get(m, "categories") {
                Some(serde_yaml_ng::Value::Sequence(s)) => s.iter().filter_map(crate::yaml::text).collect(),
                _ => Vec::new(),
            },
            target: meta_text(Some(m), "target"),
            opened_at: meta_text(Some(m), "opened_at"),
            path: meta_text(Some(m), "path").unwrap_or_default(),
        })
        .collect();
    let open_count = (sources.len() + rows.len()) as i64;
    let empty_text = (sources.is_empty() && rows.is_empty()).then(|| EMPTY_TEXT.issues.to_string());
    IssuesPanel { open_count, sources, empty_text, rows }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Closed {
    /// The note's `id:`, as the closing journal record carries it (a record has no id of its own);
    /// `None` when the note had none. Undo posts it to `set_fields`.
    pub id: Option<String>,
    /// The note's own title, as an open row carries it (`Task::title`: the file stem when the note
    /// has no `title:`), read where the note lives now.
    pub title: String,
    /// The note's `course:`, as an open row carries it. Left out of the JSON when the note has none
    /// or it is blank, so a row without one serialises as it did before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub course: Option<String>,
    pub mark: String,
    pub when: String,
    /// The path the note had when it first closed this week (the row's key, until a new note is
    /// created at that path); a later `move` or `delete` does not change it.
    pub path: String,
    /// True only for a close written by `agent:knowlu.completion` (`op: set`, `status` to `done`)
    /// whose note still reads `status: done` at `path`, so the console can offer Undo.
    pub undo: bool,
}

/// The note at vault-relative `rel` as a closed task, or `None`: it must sit under `tasks/` or
/// `archive/`, be a task by `ids::kind_for` (never an approval card, a commitment, an issue, info, a
/// grade or a course), read as a `Task` the way an open row is read, and not be back on the open
/// list (a `tasks/` note reading `status: active` was re-opened; nothing in `archive/` is open).
fn closed_task(vault: &Path, rel: &str) -> Option<Task> {
    let in_tasks = rel.starts_with("tasks/");
    if !in_tasks && !rel.starts_with("archive/") {
        return None;
    }
    let path = vault.join(rel);
    let (task, meta) = Task::from_file_with_meta(&path).ok()?;
    let reopened = in_tasks && task.status == "active";
    (crate::ids::kind_for(&path, Some(&meta)) == "task" && !reopened).then_some(task)
}

/// The days `State`'s `closed_this_week` reads: the poll reads only this bounded slice of the journal.
pub const CLOSED_THIS_WEEK_DAYS: i64 = 7;

/// The days [`closed_tasks`] reads (F-20, v0.4.3 D5): a 16-week term, loaded only when the student
/// asks ("Show earlier"), never on a poll.
pub const CLOSED_TASKS_DAYS: i64 = 120;

/// The last `days` days of the journal: progress → 100, status → done/archived, or a delete (S2
/// §7.3) — of a task, only. One row per note, in the order of each note's latest close (a re-open
/// takes the row off and a later close puts it back at that close). A record's path is followed
/// through any later `move` or `delete` of a listed note, so the note is read where it lives now:
/// [`closed_task`] decides whether it is a task still closed, and gives the row its title and class.
/// A note that cannot be read there is not listed. Reads only. `State` reads
/// [`CLOSED_THIS_WEEK_DAYS`]; [`closed_tasks`] reads [`CLOSED_TASKS_DAYS`].
///
/// `lapsed` (S2 §7.3) needs S3's `status: lapsed`, which no note carries yet; the mark set here is
/// what the journal can prove today, and this doc comment is the anatomy entry that says so.
pub fn closed_within(vault: &Path, now: DateTime, days: i64, journal: &mut crate::journal::Journal) -> Vec<Closed> {
    let since = crate::scheduling::add_days(now.date(), -days).to_string();
    // Both sides compared at second precision: a record's `ts` carries milliseconds and a `Z`
    // the formatted bound does not, so comparing the raw strings would make a record from the
    // very same second as `now` sort after it (a false "not closed yet").
    let now_bound = now.strftime("%Y-%m-%dT%H:%M:%S").to_string();
    // One row per note even when a single write closes it on two fields (progress AND status,
    // one journal moment) — keyed by path, but kept in the order of each note's latest close, not
    // the map's own key order, so the rows are chronological.
    let mut order: Vec<String> = Vec::new();
    let mut by_path: BTreeMap<String, Closed> = BTreeMap::new();
    // Where a listed note lives now, by row key, once a `move` or `delete` took it from that path.
    // Kept only while the row is listed, so a re-open forgets it.
    let mut moved_to: BTreeMap<String, String> = BTreeMap::new();
    // Paths whose latest closing record is the completion agent's `status: done`; confirmed against
    // the note once, after the loop.
    let mut completion_closes: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for r in journal.read(Some(&since), None) {
        let ts = r.get("ts").and_then(|v| v.as_str()).unwrap_or("");
        let ts_bound = ts.get(..19).unwrap_or(ts);
        if ts_bound > now_bound.as_str() {
            continue; // a record after `now` is not closed yet
        }
        let field = r.get("field").and_then(|v| v.as_str()).unwrap_or("");
        let op = r.get("op").and_then(|v| v.as_str()).unwrap_or("");
        let new = r.get("new");
        let at = r.get("path").and_then(|v| v.as_str()).unwrap_or("");
        if op == "create" {
            // A new note at a listed note's old path is a different note: the old row is re-keyed
            // to where its note lives now, and the new note starts clean at `at`.
            if let Some(to) = moved_to.remove(at) {
                if let Some(row) = by_path.remove(at) {
                    by_path.insert(to.clone(), row);
                    for p in order.iter_mut() {
                        if *p == at {
                            *p = to.clone();
                        }
                    }
                    if completion_closes.remove(at) {
                        completion_closes.insert(to);
                    }
                }
            }
        }
        // A record about a listed note at the place it has since moved to is about that row.
        let path = moved_to.iter().find(|(_, to)| to.as_str() == at).map_or_else(|| at.to_string(), |(key, _)| key.clone());
        if op == "set" && field == "status" && new.and_then(|v| v.as_str()) == Some("active") {
            // Re-opened: off the list until it closes again, and then listed at that later close.
            if by_path.remove(&path).is_some() {
                order.retain(|p| *p != path);
            }
            moved_to.remove(&path);
            completion_closes.remove(&path);
            continue;
        }
        let closes = op == "delete"
            || (field == "progress" && new.and_then(|v| v.as_i64()) == Some(100))
            || (field == "status" && matches!(new.and_then(|v| v.as_str()), Some("done") | Some("archived")));
        if (op == "move" || op == "delete") && (closes || by_path.contains_key(&path)) {
            if let Some(to) = new.and_then(|v| v.as_str()) {
                moved_to.insert(path.clone(), to.to_string());
            }
        }
        if !closes {
            continue;
        }
        let actor = r.get("actor").and_then(|v| v.as_str()).unwrap_or("");
        let mark = if crate::journal::is_human(actor) { "me" } else if actor.starts_with("agent:") { "agent" } else { "system" };
        // Each close puts the row at that close, so the rows stay in order of each note's latest
        // close; one write closing on two fields is still one row at one place.
        order.retain(|p| *p != path);
        order.push(path.clone());
        if op == "set" && field == "status" && new.and_then(|v| v.as_str()) == Some("done") && actor == crate::completion::ACTOR {
            completion_closes.insert(path.clone());
        } else {
            completion_closes.remove(&path);
        }
        by_path.insert(
            path.clone(),
            Closed {
                id: r.get("id").and_then(|v| v.as_str()).map(str::to_string),
                title: String::new(), // read from the note, after the loop
                course: None,
                mark: mark.into(),
                when: local_stamp(vault, ts),
                path,
                undo: false,
            },
        );
    }
    // Undo is offered only while the note still reads `status: done` where the agent wrote it: a
    // student who has since set it back (or moved it) has already undone it.
    for path in &completion_closes {
        let still_done = crate::ids::read_meta(&vault.join(path))
            .and_then(|meta| crate::yaml::get(&meta, "status").and_then(crate::yaml::text))
            .as_deref()
            == Some("done");
        if let Some(row) = by_path.get_mut(path) {
            row.undo = still_done;
        }
    }
    order
        .into_iter()
        .filter_map(|p| {
            let mut row = by_path.remove(&p)?;
            let task = closed_task(vault, moved_to.get(&p).unwrap_or(&p))?;
            row.title = task.title;
            row.course = task.course.filter(|c| !c.trim().is_empty());
            Some(row)
        })
        .collect()
}

/// F-20 (v0.4.3, D5): the tasks closed in the last [`CLOSED_TASKS_DAYS`], in `State`'s
/// `closed_this_week` row shape, Undo included. Loaded when the student asks, never on a poll:
/// reading a term of journal on every poll would cost more than anything else in `State`. `now` is
/// converted to UTC here, as `build_state` does, because the bound compares against journal `ts`
/// values. Reads only.
pub fn closed_tasks(vault: &Path, now: &jiff::Zoned) -> Vec<Closed> {
    let now_utc = now.timestamp().to_zoned(jiff::tz::TimeZone::UTC).datetime();
    let mut journal = crate::journal::Journal::new(vault);
    closed_within(vault, now_utc, CLOSED_TASKS_DAYS, &mut journal)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunRow {
    pub run_id: String,
    pub runner: String,
    pub started: Option<String>,
    pub ended: Option<String>,
    pub result: String,
    pub summary: String,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ExpectedRow {
    pub runner: String,
    pub due: String,
    pub status: String,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunsPanel {
    pub recent: Vec<RunRow>,
    pub expected: Vec<ExpectedRow>,
    pub warn_count: i64,
    pub empty_text: Option<String>,
    /// `expected_status`'s error, verbatim, if the schedule could not be read at all — a
    /// malformed `config/runners.yaml` entry, never a missing file (that is `Ok(vec![])`
    /// upstream).
    pub warnings: Vec<String>,
}

pub fn runs_panel(vault: &Path, now_ts: jiff::Timestamp) -> RunsPanel {
    let since = (now_ts - jiff::SignedDuration::from_hours(48)).to_zoned(jiff::tz::TimeZone::UTC).date().to_string();
    let mut runs = crate::runs::Runs::new(vault);
    let mut by_id: BTreeMap<String, RunRow> = BTreeMap::new();
    for r in runs.read(Some(&since)) {
        let id = r.get("run_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if id.is_empty() {
            continue;
        }
        let row = by_id.entry(id.clone()).or_insert_with(|| RunRow {
            run_id: id.clone(),
            runner: r.get("runner").and_then(|v| v.as_str()).unwrap_or("").into(),
            started: None,
            ended: None,
            result: "running".into(),
            summary: String::new(),
        });
        let ts = r.get("ts").and_then(|v| v.as_str()).map(|t| local_stamp(vault, t));
        match r.get("phase").and_then(|v| v.as_str()) {
            Some("start") => row.started = ts,
            Some("end") => {
                row.ended = ts;
                row.result = r.get("result").and_then(|v| v.as_str()).unwrap_or("").into();
                row.summary = r.get("summary").and_then(|v| v.as_str()).unwrap_or("").into();
            }
            _ => {}
        }
    }
    let mut recent: Vec<RunRow> = by_id.into_values().collect();
    recent.sort_by(|a, b| b.started.cmp(&a.started));
    recent.truncate(10);
    let (expected_rows, warnings) = match crate::runs::expected_status(vault, now_ts) {
        Ok(rows) => (rows, Vec::new()),
        Err(e) => (Vec::new(), vec![e]),
    };
    let expected: Vec<ExpectedRow> = expected_rows
        .into_iter()
        .map(|s| ExpectedRow { runner: s.runner, due: local_stamp(vault, &s.due), status: s.status.to_string() })
        .collect();
    let warn_count = recent.iter().filter(|r| r.result != "ok" && r.result != "running").count() as i64
        + expected.iter().filter(|e| e.status == "missing" || e.status == "crashed").count() as i64;
    let empty_text = recent.iter().all(|r| r.ended.is_none()).then(|| EMPTY_TEXT.runs.to_string());
    RunsPanel { recent, expected, warn_count, empty_text, warnings }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GaugePoint {
    pub date: String,
    pub runway_days: i64,
    pub deficit_hours: f64,
    pub must_count: i64,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gauge {
    pub points: Vec<GaugePoint>,
    pub direction: String,
}

/// Reads `runway_days`, `deficit_hours_x10`, `must_count` from the `tasks` step of each run's
/// records over the last 14 days. Nothing writes them until the cutover closes (spec §4.5), so
/// today this is always `no-history`; the reader ships now so the writer is a one-line change.
pub fn gauge(vault: &Path, now_ts: jiff::Timestamp) -> Gauge {
    let since =
        (now_ts - jiff::SignedDuration::from_hours(14 * 24)).to_zoned(jiff::tz::TimeZone::UTC).date().to_string();
    let mut runs = crate::runs::Runs::new(vault);
    let mut points = Vec::new();
    for r in runs.read(Some(&since)) {
        if r.get("phase").and_then(|v| v.as_str()) != Some("step") || r.get("name").and_then(|v| v.as_str()) != Some("tasks") {
            continue;
        }
        let Some(counts) = r.get("counts").and_then(|v| v.as_object()) else { continue };
        let (Some(rw), Some(dx10), Some(mc)) = (
            counts.get("runway_days").and_then(|v| v.as_i64()),
            counts.get("deficit_hours_x10").and_then(|v| v.as_i64()),
            counts.get("must_count").and_then(|v| v.as_i64()),
        ) else {
            continue;
        };
        points.push(GaugePoint {
            date: r.get("ts").and_then(|v| v.as_str()).unwrap_or("").chars().take(10).collect(),
            runway_days: rw,
            deficit_hours: dx10 as f64 / 10.0,
            must_count: mc,
        });
    }
    let direction = match (points.first(), points.last()) {
        (Some(a), Some(b)) if points.len() >= 2 => {
            let d = (b.runway_days - a.runway_days) as f64 - (b.deficit_hours - a.deficit_hours);
            if d > 0.5 {
                "gaining"
            } else if d < -0.5 {
                "losing"
            } else {
                "holding"
            }
        }
        _ => "no-history",
    };
    Gauge { points, direction: direction.into() }
}

// -------------------------------------------------------------------------------------------
// Task 8: delta, note_detail, build_state, state_json — one payload, never a write.
// -------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeltaRecord {
    pub ts: String,
    pub op: String,
    pub field: Option<String>,
    pub path: String,
    pub id: Option<String>,
    pub actor: String,
    pub via: String,
    pub old: serde_json::Value,
    pub new: serde_json::Value,
    pub run_id: Option<String>,
    pub text: String,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delta {
    pub since: Option<String>,
    pub since_kind: String,
    pub summary: String,
    pub records: Vec<DeltaRecord>,
    /// `true` when `records` was cut down to [`DELTA_RECORD_CAP`] newest — `summary` still
    /// reflects every record since `since`, only the display list is bounded.
    pub truncated: bool,
}

/// One journal record into one sentence a person reads, not a diff dump: `set`/`supersede` name
/// old and new; anything else just names the operation. `who` reads `via` because `detect_external`
/// (ingest.rs) journals an Obsidian hand-edit as `actor: quinn, via: external` — the phrase the
/// page needs is "an Obsidian edit", not "quinn via external".
fn describe(r: &crate::ledger::Record) -> DeltaRecord {
    let s = |k: &str| r.get(k).and_then(|v| v.as_str()).map(str::to_string);
    let (op, path, actor, via) = (
        s("op").unwrap_or_default(),
        s("path").unwrap_or_default(),
        s("actor").unwrap_or_default(),
        s("via").unwrap_or_default(),
    );
    let field = s("field");
    let old = r.get("old").cloned().unwrap_or(serde_json::Value::Null);
    let new = r.get("new").cloned().unwrap_or(serde_json::Value::Null);
    let who = if via == "external" { "an Obsidian edit".to_string() } else { format!("{actor} via {via}") };
    let text = match (op.as_str(), field.as_deref()) {
        ("set", Some(f)) => format!("{path}: {f} {} → {} ({who})", crate::ledger::dumps_value(&old), crate::ledger::dumps_value(&new)),
        ("supersede", Some(f)) => format!("{path}: {f} — {} won over {} ({who})", crate::ledger::dumps_value(&new), crate::ledger::dumps_value(&old)),
        // M2 §7.4: a body replace carries two digests and no text, so the line names the edit only.
        ("set_body", _) => format!("{path}: body edited ({who})"),
        (op, _) => format!("{path}: {op} ({who})"),
    };
    DeltaRecord { ts: s("ts").unwrap_or_default(), op, field, path, id: s("id"), actor, via, old, new, run_id: s("run_id"), text }
}

/// "Since I last looked" (spec §2), falling back to the newest run `end`; grouped one phrase per
/// (op, field, actor class). `seen_at` is the page's own last-read stamp (round-tripped by the
/// caller, never written here); with none given, the newest run `end` record stands in for it, and
/// with no run at all (`vault-full`'s pristine `state/runs/`) there is nothing to diff against.
pub fn delta(vault: &Path, now: DateTime, seen_at: Option<&str>, journal: &mut crate::journal::Journal) -> Delta {
    let _ = now;
    let (since, since_kind) = match seen_at {
        Some(s) => (Some(s.to_string()), "seen"),
        None => match newest_end_ts(vault) {
            Some(ts) => (Some(ts), "run"),
            None => (None, "none"),
        },
    };
    // R21: pass `since` whole, never sliced here -- `JsonlLedger::read` already derives its
    // own day bound via `first_chars(since, 10)` (ledger.rs) and applies the record-level
    // `ts < since` filter itself. A `&s[..10]` byte-slice on caller-supplied input (Task 9's
    // `--seen-at`, Task 10's persisted stamp) panics on anything under 10 bytes or not a char
    // boundary at 10 -- this function must never crash the page over a malformed timestamp.
    let mut records: Vec<DeltaRecord> = match &since {
        Some(s) => journal
            .read(Some(s.as_str()), None)
            .iter()
            .filter(|r| r.get("ts").and_then(|v| v.as_str()).is_some_and(|t| t > s.as_str()))
            .map(describe)
            .collect(),
        None => Vec::new(),
    };
    records.sort_by(|a, b| a.ts.cmp(&b.ts));
    let mut groups: BTreeMap<(String, String, String), i64> = BTreeMap::new();
    for r in &records {
        let class = if crate::journal::is_human(&r.actor) { "you" } else if r.actor.starts_with("agent:") { "agent" } else { "system" };
        *groups.entry((r.op.clone(), r.field.clone().unwrap_or_default(), class.into())).or_insert(0) += 1;
    }
    let summary = groups
        .iter()
        .map(|((op, field, class), n)| if field.is_empty() { format!("{n} {op} by {class}") } else { format!("{n} {field} {op} by {class}") })
        .collect::<Vec<_>>()
        .join(" · ");
    // The summary above covers every record since `since`; only the display list is bounded —
    // a page must never be asked to render an unbounded diff.
    let truncated = records.len() > DELTA_RECORD_CAP;
    if truncated {
        records.drain(..records.len() - DELTA_RECORD_CAP);
    }
    Delta { since, since_kind: since_kind.into(), summary, records, truncated }
}

fn newest_end_ts(vault: &Path) -> Option<String> {
    let mut runs = crate::runs::Runs::new(vault);
    runs.read(None)
        .into_iter()
        .filter(|r| r.get("phase").and_then(|v| v.as_str()) == Some("end"))
        .filter_map(|r| r.get("ts").and_then(|v| v.as_str()).map(str::to_string))
        .max()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NoteDetail {
    pub id: String,
    pub path: String,
    pub slug: String,
    pub folder: String,
    pub frontmatter: serde_json::Value,
    pub body: String,
    pub judgment: serde_json::Value,
    pub history: Vec<DeltaRecord>,
    pub row: Option<Row>,
}

/// One note, read for the console's detail pane: its frontmatter as JSON (the one sanctioned raw
/// dump — `state_json` is the only *serialiser*, this is a *read*), its body, its `judgment:`
/// block, its full journal history newest-first, and its row when it is an active task (so the
/// pane can show the same start-by/slack/why the list does, not a second computation of them).
/// Re-loads the vault via [`load`] to build that row — one extra full read per detail click, never
/// cached, so the pane can never show a row staler than the note it is attached to.
pub fn note_detail(vault: &Path, id: &str, today: Date, journal: &mut crate::journal::Journal) -> Option<NoteDetail> {
    let path = crate::ids::build_index(vault).remove(id)?;
    let text = crate::pystr::read_text(&path).ok()?;
    let (meta, body) = crate::models::split_frontmatter(&text).ok()?;
    let rel = crate::ids::rel(vault, &path);
    let folder = rel.split('/').next().unwrap_or("").to_string();
    let slug = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let history: Vec<DeltaRecord> = journal.records_for(id, None).iter().rev().map(describe).collect();
    // R22: the same amendments a list row would badge — a task's drawer must not disagree
    // with the row that opened it about a pending amendment. `read_approvals` is a read-only
    // scan (proven write-free by `build_state_never_writes`), never `process_approvals`.
    let row = if folder == "tasks" {
        let l = load(vault, today);
        let ar = read_approvals(vault, today);
        l.ranked.iter().find(|t| t.slug == slug).map(|t| row(&l, t, today, &ar.amendments))
    } else {
        None
    };
    Some(NoteDetail {
        id: id.to_string(),
        path: rel,
        slug,
        folder,
        frontmatter: crate::yaml::to_json(&serde_yaml_ng::Value::Mapping(meta.clone())),
        body,
        judgment: crate::yaml::get(&meta, "judgment").map(crate::yaml::to_json).unwrap_or(serde_json::Value::Null),
        history,
        row,
    })
}

/// How many class colours the page has (`--c1` to `--c16`); with every slot held, a seventeenth
/// active class shares a colour ([`courses`]).
pub const COURSE_SLOTS: usize = 16;

/// One course note, read for the page (v0.4.0 note §7): the sidebar, the domain row, the Classes
/// list and every class colour read it. Each field is always serialised (`null` or `[]` when there
/// is nothing), except `id`, skipped when absent, so a note with none keeps today's key set; only
/// `State::courses` itself is left out when empty.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CourseEntry {
    /// The note's `id:` when it is an opaque id (`ids::is_id`, as `write` reads a note's id): what
    /// the page calls `set_fields` with to end a class or make it current (v0.4.3 D9). A slug is
    /// never an object id. A note made by hand has none until the next `rank` gives it one, and
    /// of two entries whose notes carry one id neither has it until `rank` re-ids the later note
    /// ([`courses`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `slug:`, else the file stem: the key a task's `course:` names (read as `grades` reads it).
    pub slug: String,
    /// `title:`, else the slug: the code ("ABC 101") the wizard titles a course note with.
    pub title: String,
    /// `name:`, the school's own name for the course.
    pub name: Option<String>,
    /// `status:` trimmed, as `commitments::active_courses` reads it; `None` (absent or blank) reads
    /// as active there and on the page (M1).
    pub status: Option<String>,
    /// `"c1"` to `"c16"`: the colour the class first had, by [`courses`]' slot rule (D8).
    pub slot: String,
    /// The vault-wide status word's rule over this course's open tasks alone; `None` with none.
    pub standing: Option<String>,
    /// The compact codes `commitments::code_table` maps to this slug, in its (sorted) order (N7).
    pub codes: Vec<String>,
}

/// Every readable `courses/*.md` note as a [`CourseEntry`], one per slug, in
/// `grades::course_grades`'s order `(title lowercased, title, slug)`. A note whose frontmatter
/// does not read is skipped, as `grades` skips it, and takes no slot. Of two notes naming one slug
/// the first in file-name order is the course and the other is skipped, as
/// `commitments::active_courses` keeps one note per slug.
///
/// * **Id** (v0.4.3 D9). The note's `id:` when it is an opaque id. An id two entries carry is left
///   off both: a write resolves an id to the first note by path, so the control on a copied note's
///   page would end the other class. `rank` re-ids the later note, and each then carries its own.
/// * **Slot** (v0.4.3 D8, T-21: a class keeps the colour it first had). The classes are ordered by
///   the date [`COURSE_ORDER_FILE`] gives each slug (its note's first `create` record), then by
///   slug; a slug the file lacks goes after the dated ones, by slug, and with no file (or one that
///   does not read) the order is slug order. The class at position `i` owns `c{(i mod 16) + 1}`.
///   An active class (status absent or `active`, as `commitments::active_courses` reads it) whose
///   own slot an earlier active class holds takes the next slot after it, wrapping from c16 to c1,
///   that no earlier active class holds; with none free it keeps its own and shares a colour. An
///   ended class always keeps its own. So adding a class or ending one moves no colour in a vault
///   of sixteen classes or fewer, and slugs are unique here, so the slots are total and repeatable.
/// * **Standing** (ruling 5, A3). `status_word(runway_days(..))` over the course's own active tasks
///   (`l.ranked` whose `course` is the slug): the vault-wide word's rule on a subset, so an undated
///   task reads `ahead` as it does vault-wide. No active task: `None`.
/// * **Codes** (N7). The keys `code_table` gives this slug. Its warnings (a code two courses claim)
///   are not this region's: they stay where `code_table`'s other callers put them.
///
/// Reads only; one listing of `courses/`, the small order file and one `code_table` read per page.
/// It never reads the journal.
pub fn courses(vault: &Path, l: &Loaded, today: Date) -> Vec<CourseEntry> {
    let field = |meta: &Mapping, key: &str| meta_text(Some(meta), key).filter(|s| !s.is_empty());
    let mut entries: Vec<CourseEntry> = course_notes(vault)
        .into_iter()
        .map(|(_, meta, slug)| {
            let title = field(&meta, "title").unwrap_or_else(|| slug.clone());
            CourseEntry {
                id: meta_text(Some(&meta), "id").filter(|s| crate::ids::is_id(s)),
                name: field(&meta, "name"),
                status: field(&meta, "status").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
                slot: String::new(),
                standing: None,
                codes: Vec::new(),
                slug,
                title,
            }
        })
        .collect();
    if entries.is_empty() {
        return entries;
    }
    // An id two entries carry (a note copied by hand, until `rank` re-ids the later one) resolves
    // to the first note by path alone, so neither entry carries it and the page draws no control
    // for either, as for a note with no id.
    let mut carried: BTreeMap<String, usize> = BTreeMap::new();
    for id in entries.iter().filter_map(|e| e.id.as_ref()) {
        *carried.entry(id.clone()).or_default() += 1;
    }
    for entry in &mut entries {
        if entry.id.as_ref().is_some_and(|id| carried[id] > 1) {
            entry.id = None;
        }
    }
    // D8: the dated classes by (first-create date, slug), then the rest by slug.
    let dates = read_course_order(vault);
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|&a, &b| {
        let key = |i: usize| (dates.get(&entries[i].slug).is_none(), dates.get(&entries[i].slug), &entries[i].slug);
        key(a).cmp(&key(b))
    });
    let mut held = [false; COURSE_SLOTS];
    for (i, &at) in order.iter().enumerate() {
        let own = i % COURSE_SLOTS;
        let active = entries[at].status.as_deref().is_none_or(|s| s == "active");
        let slot = if active {
            let free = (0..COURSE_SLOTS).map(|k| (own + k) % COURSE_SLOTS).find(|&s| !held[s]).unwrap_or(own);
            held[free] = true;
            free
        } else {
            own
        };
        entries[at].slot = format!("c{}", slot + 1);
    }
    let (table, _warnings) = crate::commitments::code_table(vault);
    for entry in &mut entries {
        let mine: Vec<Task> =
            l.ranked.iter().filter(|t| t.course.as_deref() == Some(entry.slug.as_str())).cloned().collect();
        entry.standing = (!mine.is_empty()).then(|| status_word(runway_days(&mine, today, &l.cal)).to_string());
        entry.codes = table.iter().filter(|(_, owner)| **owner == entry.slug).map(|(code, _)| code.clone()).collect();
    }
    entries.sort_by(|a, b| (a.title.to_lowercase(), &a.title, &a.slug).cmp(&(b.title.to_lowercase(), &b.title, &b.slug)));
    entries
}

/// The order file (v0.4.3 D8): `{slug: "YYYY-MM-DD"}`, each course with the vault-local date of
/// its note's first `create` journal record. A cache `rank` rebuilds from the journal every run
/// ([`write_course_order`]), so the poll never reads the journal; deleting it changes nothing
/// after the next slot.
pub const COURSE_ORDER_FILE: &str = "state/course-order.json";

/// Every readable `courses/*.md` note, one per slug, in file-name order: `(path, frontmatter,
/// slug)`. A note whose frontmatter does not read is skipped; of two notes naming one slug the first
/// in file-name order is kept, as `commitments::active_courses` keeps one note per slug.
fn course_notes(vault: &Path) -> Vec<(std::path::PathBuf, Mapping, String)> {
    let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir(vault.join("courses"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "md"))
        .collect();
    paths.sort();
    let mut seen = std::collections::BTreeSet::new();
    paths
        .into_iter()
        .filter_map(|path| {
            let meta = crate::ids::read_meta(&path)?;
            let stem = path.file_stem()?.to_string_lossy().to_string();
            let slug = meta_text(Some(&meta), "slug").filter(|s| !s.is_empty()).unwrap_or(stem);
            Some((path, meta, slug))
        })
        .filter(|(_, _, slug)| seen.insert(slug.clone()))
        .collect()
}

/// The order file's value, or `None` when `courses/` holds no readable note (then `rank` writes
/// nothing, so no fixture vault gets one). Each note's first `create` record is the first, in
/// `records`' order (the journal's sorted order), whose `id` is the note's `id:`; else, for a note
/// whose id no record names, the first whose `path` is the note's own. Its `ts` is read in the
/// vault's zone (`cli::vault_zone`). A note with neither, or whose record's `ts` does not read, is
/// left out, and [`courses`] puts it after the dated ones.
pub fn course_order(vault: &Path, records: &[crate::ledger::Record]) -> Option<serde_json::Value> {
    let notes = course_notes(vault);
    if notes.is_empty() {
        return None;
    }
    let mut by_id: BTreeMap<&str, &str> = BTreeMap::new();
    let mut by_path: BTreeMap<&str, &str> = BTreeMap::new();
    for r in records {
        let text = |key: &str| r.get(key).and_then(|v| v.as_str());
        if text("op") != Some("create") {
            continue;
        }
        let Some(ts) = text("ts") else { continue };
        if let Some(id) = text("id").filter(|s| !s.is_empty()) {
            by_id.entry(id).or_insert(ts);
        }
        if let Some(path) = text("path") {
            by_path.entry(path).or_insert(ts);
        }
    }
    let tz = crate::cli::vault_zone(vault);
    let mut out = serde_json::Map::new();
    for (path, meta, slug) in &notes {
        let id = meta_text(Some(meta), "id").filter(|s| !s.is_empty());
        let rel = crate::ids::rel(vault, path);
        let ts = id.as_deref().and_then(|id| by_id.get(id)).or_else(|| by_path.get(rel.as_str()));
        let Some(date) = ts.and_then(|ts| ts.parse::<jiff::Timestamp>().ok()).map(|t| t.to_zoned(tz.clone()).date())
        else {
            continue;
        };
        out.insert(slug.clone(), serde_json::Value::String(date.to_string()));
    }
    Some(serde_json::Value::Object(out))
}

/// `rank`'s one call (D8): [`course_order`] to [`COURSE_ORDER_FILE`] through
/// `ledger::dumps_value`, written beside and renamed over, so a crash leaves the old file whole.
/// `Ok(false)`, writing nothing, when `courses/` holds no note. The one writer in this module:
/// `rank` calls it, and nothing `build_state` reaches does.
pub fn write_course_order(vault: &Path, records: &[crate::ledger::Record]) -> std::io::Result<bool> {
    let Some(value) = course_order(vault, records) else { return Ok(false) };
    let path = vault.join(COURSE_ORDER_FILE);
    std::fs::create_dir_all(vault.join("state"))?;
    let tmp = path.with_file_name(format!("course-order.json.tmp{}", std::process::id()));
    std::fs::write(&tmp, format!("{}\n", crate::ledger::dumps_value(&value)))?;
    std::fs::rename(&tmp, &path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(true)
}

/// [`COURSE_ORDER_FILE`] as `slug -> date`; empty when it is missing or does not read.
fn read_course_order(vault: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(vault.join(COURSE_ORDER_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Empty {
    pub active: bool,
    pub must_do: Option<String>,
    pub recommended: Option<String>,
    pub the_day: Option<String>,
    /// Always present, never null: the page reaches its empty branch by three routes (no
    /// gauge, `no-history`, or no points) and only one of them is the direction, so an
    /// Option here would render the literal "null" on the other two.
    pub gauge: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct State {
    pub schema: u32,
    pub view: String,
    pub today: String,
    pub now: String,
    pub revision: String,
    pub topline: Topline,
    pub delta: Delta,
    pub verdict: Verdict,
    pub meter: Meter,
    pub gauge: Gauge,
    pub must_do: MustDo,
    pub recommended: Recommended,
    pub list: Option<RankedList>,
    pub the_day: TheDay,
    /// F-08 (v0.4.3 D1): every later day's calendar events ([`calendar_events`]), on the four
    /// horizon views only. Empty, and so absent from the JSON, on the today view and every
    /// rail-only view, so the three surface references stay byte-identical.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub calendar_events: Vec<CalendarEventRow>,
    pub decisions: Decisions,
    pub ahead: Ahead,
    pub coming_up: Vec<ComingUp>,
    pub good_to_know: Vec<InfoItem>,
    pub closed_this_week: Vec<Closed>,
    pub runs_panel: RunsPanel,
    pub issues_panel: IssuesPanel,
    pub nav_counts: NavCounts,
    pub empty: Empty,
    pub texts: Texts,
    pub unreadable: Vec<String>,
    /// §6.4's "what moved", on the today view only; omitted (not `null`) when there is none, so a
    /// vault with no planning-day note serialises exactly as before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved: Option<crate::commitments::Moved>,
    /// Every course note (v0.4.0 note §7, [`courses`]): slot, standing and codes per class.
    /// Omitted when empty, so a vault with no `courses/` notes (the three oracle vaults) serialises
    /// exactly as before and the three surface references stay byte-identical.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub courses: Vec<CourseEntry>,
    /// The Grades strip (grades spec §8): one entry per course with grade notes. Omitted when
    /// empty, so a vault with no `grades/` notes serialises exactly as before and the three
    /// surface references stay byte-identical.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub grades: Vec<crate::grades::CourseGrade>,
    /// Every `Journal::warnings()` this build touched (a malformed journal line) — collected
    /// once, after every builder that opens the shared `Journal` has run.
    pub warnings: Vec<String>,
}

/// Assembles one page's worth of read model from one vault read: every builder above, called with
/// the arguments it actually takes, never a second load of `tasks/` or a second approvals scan.
/// `horizon` is `None` for `Today` and every rail-only view (`Decisions`, `GoodToKnow`, `Issues`,
/// `Runs`) — only the four horizon views (`Overdue`/`Week`/`Later`/`AllActive`) carry a `list`.
pub fn build_state(vault: &Path, view: View, today: Date, now: &jiff::Zoned, seen_at: Option<&str>) -> State {
    build_state_with(vault, view, today, now, seen_at, None)
}

/// `surface --view today --window '<flow sequence>'` (§6.4 "Preview", the phase-2 window editor's
/// data source): the today view under a proposed planning window, with `moved` against the
/// **current** window. `window` is validated as a planning-day note's `window` is, strictly; an
/// invalid one, or any view but today, is an `Err` the CLI turns into exit 2. Writes nothing.
pub fn build_state_preview(
    vault: &Path,
    view: View,
    today: Date,
    now: &jiff::Zoned,
    seen_at: Option<&str>,
    window: &str,
) -> Result<State, String> {
    if view != View::Today {
        return Err(format!("--window previews the today view, not {:?}", view.name()));
    }
    let window = crate::commitments::parse_window(window)?;
    Ok(build_state_with(vault, view, today, now, seen_at, Some(&window)))
}

fn build_state_with(
    vault: &Path,
    view: View,
    today: Date,
    now: &jiff::Zoned,
    seen_at: Option<&str>,
    preview: Option<&Window>,
) -> State {
    let civil = now.datetime();
    let l = load_at(vault, today, preview, Some(civil));
    // `closed_this_week`'s "not closed yet" bound compares against journal `ts` values, which
    // are UTC ISO strings — `civil` above is the vault-LOCAL wall clock (it feeds the page's
    // displayed `now`), so this is a separate conversion, not a reuse of `civil`.
    let now_utc = now.timestamp().to_zoned(jiff::tz::TimeZone::UTC).datetime();
    let mut journal = crate::journal::Journal::new(vault);
    let ar = read_approvals(vault, today);
    let good = good_to_know(vault);
    let issues = issues_panel(vault);
    let runs = runs_panel(vault, now.timestamp());
    let horizon = match view {
        View::Overdue => Some("overdue"),
        View::Week => Some("week"),
        View::Later => Some("later"),
        View::AllActive => Some("all"),
        _ => None,
    };
    let must = must_do(vault, &l, today, &ar.amendments);
    let rec = recommended(&l, today);
    let day = the_day(&l, today);
    let mut state = State {
        schema: 1,
        view: view.name().into(),
        today: today.to_string(),
        now: civil.strftime("%Y-%m-%dT%H:%M").to_string(),
        revision: String::new(),
        topline: topline(vault, &l, today),
        delta: delta(vault, civil, seen_at, &mut journal),
        verdict: verdict(&l, today),
        meter: meter(&l, today),
        gauge: gauge(vault, now.timestamp()),
        empty: Empty { active: !l.ranked.is_empty(), must_do: must.empty_text.clone(), recommended: rec.empty_text.clone(), the_day: day.empty_text.clone(), gauge: EMPTY_TEXT.gauge },
        texts: Texts { coming_up: EMPTY_TEXT.coming_up, info: EMPTY_TEXT.info, closed: EMPTY_TEXT.closed, offline: EMPTY_TEXT.offline },
        must_do: must,
        recommended: rec,
        list: horizon.map(|h| ranked_list(&l, today, h, &ar.amendments)),
        calendar_events: if horizon.is_some() { calendar_events(&l, today) } else { Vec::new() },
        the_day: day,
        decisions: decisions(vault, today, &ar, &l.planning),
        ahead: ahead(&l, today),
        coming_up: coming_up(vault, today, civil),
        nav_counts: nav_counts(&l, today, ar.pending, good.len() as i64, issues.open_count, runs.warn_count),
        good_to_know: good,
        closed_this_week: closed_within(vault, now_utc, CLOSED_THIS_WEEK_DAYS, &mut journal),
        runs_panel: runs,
        issues_panel: issues,
        unreadable: l.unreadable.iter().map(|n| format!("tasks/{n}")).collect(),
        moved: if view == View::Today { l.moved.clone() } else { None },
        courses: courses(vault, &l, today),
        grades: crate::grades::course_grades(vault, civil),
        warnings: Vec::new(),
    };
    state.warnings = journal.warnings().to_vec();
    state.revision = revision(&state);
    state
}

/// sha1 over the payload minus the fields that move on every call (`now`, `revision`) — identical
/// means the page repaints nothing (S2 §9.7). `delta.since` stays in: a changed window (a new
/// `seen_at`, or a fresh run's `end` record standing in for one) is a legitimate reason to repaint,
/// not the clock noise `now`/`revision` themselves are.
fn revision(state: &State) -> String {
    use sha1::Digest;
    let mut v = serde_json::to_value(state).unwrap_or(serde_json::Value::Null);
    if let Some(o) = v.as_object_mut() {
        o.remove("now");
        o.remove("revision");
    }
    let mut h = sha1::Sha1::new();
    h.update(crate::ledger::dumps_value(&v).as_bytes());
    let digest = h.finalize();
    digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

/// `revision`, made `pub` under this name: the CLI's `--build-sha` override mutates
/// `state.topline.engine_build` after `build_state` returns, so it must recompute the revision
/// over the overridden payload rather than serve the stale one `build_state` already stamped.
pub fn revision_of(state: &State) -> String {
    revision(state)
}

/// The one serialiser: `State` → Python-shaped JSON (sorted keys, `", "`/`": "` separators) via
/// `ledger::dumps_value`, so the CLI's `state.json`, a future reference file, and any test all read
/// the same bytes `serde_json::to_string` would not produce.
pub fn state_json(state: &State) -> String {
    crate::ledger::dumps_value(&serde_json::to_value(state).unwrap_or(serde_json::Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::Date;
    use std::path::Path;

    pub(super) const TODAY: Date = Date::constant(2026, 8, 28);
    pub(super) fn full() -> Loaded { load(Path::new("tests/fixtures/vault-full"), TODAY) }

    fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let target = dst.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                copy_dir_all(&entry.path(), &target)?;
            } else {
                std::fs::copy(entry.path(), &target)?;
            }
        }
        Ok(())
    }

    /// A private scratch copy of `tests/fixtures/vault-full`, safe for a test to mutate — remove
    /// notes, corrupt a journal file, rewrite `config/runners.yaml`. Every call gets its own
    /// directory (an atomic counter, not just the process id) so tests running in parallel
    /// threads never see each other's edits.
    ///
    /// R-P3: the checked-in fixture may lack `config/runners.yaml` or a vault timezone; if the
    /// copy lacks either, plant the values this plan uses throughout (cloud 13:00/20:00 UTC
    /// grace 45; local 12:00/18:00 America/Chicago grace 20) — in the scratch copy only, never
    /// under `tests/fixtures/`.
    pub(super) fn fixture_full() -> std::path::PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("qo-fixture-full-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        copy_dir_all(Path::new("tests/fixtures/vault-full"), &dir).unwrap();
        let runners = dir.join("config").join("runners.yaml");
        if !runners.exists() {
            std::fs::write(
                &runners,
                "runners:\n  - name: cloud\n    times: [\"13:00\", \"20:00\"]\n    tz: UTC\n    grace_minutes: 45\n  - name: local\n    times: [\"12:00\", \"18:00\"]\n    tz: America/Chicago\n    grace_minutes: 20\n",
            )
            .unwrap();
        }
        let ingest = dir.join("config").join("ingest.yaml");
        let text = std::fs::read_to_string(&ingest).unwrap_or_default();
        if !text.contains("timezone:") {
            std::fs::write(&ingest, format!("timezone: America/Chicago\n{text}")).unwrap();
        }
        dir
    }

    /// `2026-08-28`, the date every other fixture-full test already pins.
    pub(super) fn pinned_today() -> Date {
        TODAY
    }

    /// `2026-08-28T09:00` America/Chicago — the same moment `zoned(TODAY)` below builds, and the
    /// one the reference regeneration recipe passes as `--now`.
    pub(super) fn pinned_now() -> jiff::Zoned {
        zoned(TODAY)
    }

    #[test]
    fn view_parses_the_nine_names_and_nothing_else() {
        for (name, view) in [("today", View::Today), ("overdue", View::Overdue), ("week", View::Week), ("later", View::Later), ("all", View::AllActive), ("decisions", View::Decisions), ("good-to-know", View::GoodToKnow), ("issues", View::Issues), ("runs", View::Runs)] {
            assert_eq!(View::parse(name), Some(view));
            assert_eq!(View::parse(name).unwrap().name(), name);
        }
        assert_eq!(View::parse("Today"), None);
    }

    #[test]
    fn load_reads_the_full_fixture_the_way_the_runner_does() {
        let l = full();
        assert_eq!(l.ranked.len(), 5);
        assert!(l.unreadable.is_empty());
        assert_eq!(l.ranked[0].slug, "cs-100-hw-01");
        assert_eq!(l.takes.len(), 2);
        assert_eq!(l.cal.capacity(TODAY), 6.0);
    }

    #[test]
    fn verdict_matches_the_golden_page() {
        let v = verdict(&full(), TODAY);
        assert_eq!((v.runway_days, v.word.as_str(), v.active), (-4.0, "behind", 5));
        assert_eq!((v.capacity_hours, v.template_hours, v.calendar_hours, v.must_hours), (6.0, 8.25, 2.25, 3.0));
        assert_eq!(v.capacity_text, "Capacity today: 6.0h (template 8.25h − 2.25h calendar)");
        assert!(v.overflow_sentence.is_none(), "3.0h fits in 6.0h");
        assert!(v.headline.contains("behind"), "{}", v.headline);
        assert!(v.lede.contains("3.0") && v.lede.contains("6.0"), "{}", v.lede);
    }

    #[test]
    fn meter_arithmetic_on_the_golden_day() {
        let m = meter(&full(), TODAY);
        assert_eq!((m.block_minutes, m.fit_blocks, m.spill_blocks, m.capped), (30, 12, 0, 0));
        assert_eq!(m.spill_hours, 0.0);
        assert!(m.spill_items.is_empty());
    }

    #[test]
    fn meter_caps_spill_at_120_blocks_and_says_how_many_more() {
        let mut l = full();
        // 30 overdue tasks of 5h each: 150h of must-do against 6h.
        let proto = l.ranked[0].clone();
        l.ranked = (0..30).map(|i| { let mut t = proto.clone(); t.slug = format!("t{i}"); t.title = format!("T{i}"); t.effort_hours = 5.0; t.progress = 0; t }).collect();
        let m = meter(&l, TODAY);
        assert_eq!(m.spill_blocks, 120);
        assert_eq!(m.capped, (150.0f64 * 2.0).ceil() as i64 - 12 - 120);
        assert_eq!(m.spill_items.len(), 29, "the first 5h task fits partly; the rest spill");
    }

    #[test]
    fn nav_counts_carry_hours_and_partition_the_dated_tasks() {
        let l = full();
        let n = nav_counts(&l, TODAY, 2, 0, 0, 0);
        assert_eq!((n.today.count, n.today.hours), (2, 3.0));
        assert_eq!((n.overdue.count, n.overdue.hours), (2, 3.0));
        assert_eq!((n.week.count, n.week.hours), (2, 5.3));   // GN 103 8/31, BUI 101 9/1
        assert_eq!((n.later.count, n.later.hours), (1, 12.0));
        assert_eq!(n.undated.count, 0);
        assert_eq!((n.all.count, n.all.hours), (5, 20.3));
        assert_eq!(n.decisions.count, 2);
    }

    #[test]
    fn topline_names_the_runner_and_the_runway() {
        let t = topline(Path::new("tests/fixtures/vault-full"), &full(), TODAY);
        assert_eq!(t.date, "Fri 28 Aug");
        assert_eq!((t.runway_days, t.status_word.as_str(), t.active), (-4.0, "behind", 5));
        assert_eq!(t.engine_build.is_some(), crate::BUILD_SHA.is_some());
        // `vault-full`'s state/runs/ holds only .gitkeep — no `end` record to read.
        assert!(t.generated_at.is_none() && t.generated_by.is_none());
    }

    #[test]
    fn round1_ties_to_even_like_round2_and_todays_own_one_decimal_display() {
        assert_eq!(round1(0.25), 0.2);
        assert_eq!(round1(1.25), 1.2);
    }

    /// A vault whose `state/runs/` holds a real `end` record: `topline` must read it back through
    /// the vault's own timezone, not UTC — `20:55:12.345Z` in `America/Chicago` (CDT, UTC-5 on
    /// this date) is `15:55`, the same arithmetic `local_now`'s tests pin in `cli.rs`. The record
    /// is written through `runs::Runs::append` — the seam `ledger::only_this_module_opens_ledger_files`
    /// polices — never by naming a `.jsonl` path here.
    #[test]
    fn topline_reads_the_newest_end_record_in_the_vaults_own_zone() {
        let dir = std::env::temp_dir().join(format!(
            "qo-surface-topline-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::create_dir_all(dir.join("tasks")).unwrap();
        std::fs::copy(
            "tests/fixtures/vault-s1/config/planning.yaml",
            dir.join("config").join("planning.yaml"),
        )
        .unwrap();
        std::fs::copy(
            "tests/fixtures/vault-s1/config/week_template.yaml",
            dir.join("config").join("week_template.yaml"),
        )
        .unwrap();
        crate::pystr::write_text(&dir.join("config").join("ingest.yaml"), "timezone: America/Chicago\n").unwrap();

        let runs = crate::runs::Runs::new(&dir);
        let mut start: crate::ledger::Record = serde_json::from_value(serde_json::json!({
            "phase": "start", "ts": "2026-09-01T17:00:03.000Z", "runner": "manual",
            "run_id": "manual-2026-09-01T17:00:03Z",
        }))
        .unwrap();
        runs.append(&mut start).unwrap();
        let mut end: crate::ledger::Record = serde_json::from_value(serde_json::json!({
            "phase": "end", "ts": "2026-09-01T20:55:12.345Z", "runner": "manual",
            "run_id": "manual-2026-09-01T17:00:03Z", "result": "ok",
            "summary": "today.md refreshed (5 active)",
        }))
        .unwrap();
        runs.append(&mut end).unwrap();

        let l = load(&dir, TODAY);
        let t = topline(&dir, &l, TODAY);
        assert_eq!(t.generated_at.as_deref(), Some("2026-09-01 15:55"));
        assert_eq!(t.generated_by.as_deref(), Some("manual"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rows_carry_start_by_slack_and_hours_from_the_golden_page() {
        let l = full();
        let rows: Vec<Row> = l.ranked.iter().map(|t| row(&l, t, TODAY, &[])).collect();
        assert_eq!(rows.iter().map(|r| r.start_by.as_deref().unwrap()).collect::<Vec<_>>(), ["8/24", "8/26", "8/29", "8/30", "9/19"]);
        assert_eq!(rows.iter().map(|r| r.overdue_start).collect::<Vec<_>>(), [true, true, false, false, false]);
        assert_eq!(rows.iter().map(|r| r.slack_days.unwrap()).collect::<Vec<_>>(), [-4.0, -2.0, 1.0, 2.0, 22.0]);
        assert_eq!(rows.iter().map(|r| r.hours).collect::<Vec<_>>(), [2.5, 0.5, 2.8, 2.5, 12.0]);
        assert_eq!(rows[4].oversized, true, "PH 106 has 12.0h left");
        assert_eq!(rows[0].urgency, "od");
        assert!(rows[0].why.contains("start by 8/24"), "{}", rows[0].why);
    }

    #[test]
    fn must_do_groups_carry_hours_and_the_pending_amendment() {
        let l = full();
        let amendments = vec![PendingAmendment { target: "tasks/ph-106-exam-1-prep.md".into(), title: "PH 106 Exam 1 prep".into(), urgency: "increases".into(), proposal: "amend-ph-106-due".into(), changes: crate::yaml::mapping_of("due:\n  from: 2026-09-25T09:00\n  to: 2026-09-22T09:00"), age_days: 0 }];
        let md = must_do(Path::new("tests/fixtures/vault-full"), &l, TODAY, &amendments);
        assert_eq!((md.total_count, md.total_hours), (2, 3.0));
        assert_eq!(md.groups.iter().map(|g| (g.label.as_str(), g.count, g.hours)).collect::<Vec<_>>(), [("Overdue", 2, 3.0)]);
        assert_eq!(md.amendments.len(), 1);
        assert_eq!(md.amendments[0].due_move.as_deref(), Some("9/25 → 9/22 (3 days EARLIER)"));
        assert_eq!(md.amendments[0].proposal_path, "approvals/amend-ph-106-due.md");
        assert!(md.empty_text.is_none());
    }

    #[test]
    fn a_pending_amendment_badges_the_row_it_would_change_and_no_other() {
        let l = full();
        let amendments = vec![PendingAmendment { target: "tasks/ph-106-exam-1-prep.md".into(), title: "PH 106 Exam 1 prep".into(), urgency: "increases".into(), proposal: "amend-ph-106-due".into(), changes: crate::yaml::mapping_of("due:\n  from: 2026-09-25T09:00\n  to: 2026-09-22T09:00"), age_days: 0 }];
        let ph = l.ranked.iter().find(|t| t.slug == "ph-106-exam-1-prep").unwrap();
        let badge = row(&l, ph, TODAY, &amendments).amend_badge.expect("badge");
        assert_eq!((badge.fields.as_slice(), badge.proposal.as_str(), badge.urgency.as_str()), (&["due".to_string()][..], "amend-ph-106-due", "increases"));
        assert!(badge.sentence.contains("9/22"), "{}", badge.sentence);
        assert!(row(&l, &l.ranked[0], TODAY, &amendments).amend_badge.is_none());
    }

    #[test]
    fn every_task_is_reachable_across_the_horizon_lists_and_undated_is_its_own_group() {
        let mut l = full();
        let mut undated = l.ranked[0].clone();
        undated.slug = "undated".into(); undated.due = None;
        l.ranked.push(undated);
        let mut seen: Vec<String> = ["overdue", "week", "later", "undated"].iter().flat_map(|h| ranked_list(&l, TODAY, h, &[]).rows.into_iter().map(|r| r.slug)).collect();
        seen.sort();
        let mut all: Vec<String> = l.ranked.iter().map(|t| t.slug.clone()).collect();
        all.sort();
        assert_eq!(seen, all);
        assert_eq!(ranked_list(&l, TODAY, "undated", &[]).rows.len(), 1);
        assert_eq!(ranked_list(&l, TODAY, "all", &[]).count, 6);
    }

    #[test]
    fn sort_is_start_by_then_due_not_importance() {
        let l = full();
        let list = ranked_list(&l, TODAY, "all", &[]);
        let keys: Vec<(Option<String>, Option<String>)> = list.rows.iter().map(|r| (r.start_by.clone(), r.due.clone())).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "rows must already be in start_by, due order");
    }

    #[test]
    fn recommended_shows_the_take_and_what_is_left_like_the_golden_page() {
        let r = recommended(&full(), TODAY);
        assert_eq!(r.rows.iter().map(|x| (x.row.slug.as_str(), x.take_hours, x.of_hours)).collect::<Vec<_>>(), [("gn-103-hausaufgaben-2026-08-31", 2.0, 2.8), ("bui-101-reading-augustine-iv-vi", 1.0, 2.5)]);
        assert_eq!(r.spare_hours, 3.0);
        assert!(r.commitments.is_empty() && r.empty_text.is_none());
    }

    #[test]
    fn the_day_on_the_golden_friday() {
        let d = the_day(&full(), TODAY);
        let shape: Vec<(&str, &str, &str, f64)> = d.blocks.iter().map(|b| (b.start.as_str(), b.end.as_str(), b.kind.as_str(), b.hours)).collect();
        assert_eq!(shape, [
            ("08:00", "09:00", "free", 1.0), ("09:00", "10:00", "busy", 1.0), ("10:00", "12:00", "free", 2.0),
            ("12:00", "12:50", "class", 0.83), ("13:00", "13:45", "class", 0.75), ("14:00", "15:00", "busy", 1.0), ("15:00", "18:00", "free", 3.0),
        ]);
        assert_eq!(d.blocks[1].label, "PH 106 Lecture");
        let last = d.blocks.last().unwrap();
        assert_eq!(last.takes.iter().map(|t| (t.title.as_str(), t.hours, t.of_hours)).collect::<Vec<_>>().len(), 2);
        assert_eq!((last.takes[0].hours, last.takes[0].of_hours), (2.0, 2.8));
        assert_eq!((d.open_hours, d.commitments_hours), (6.0, 0.0));
        assert!(d.all_day.is_empty() && d.empty_text.is_none());
    }

    #[test]
    fn commitments_are_commitments_and_reduce_open_hours_but_never_appear_as_blocks() {
        let mut l = full();
        l.planning.recurring.push(crate::planning::Recurring { name: "Gym".into(), hours: 1.5, days: vec!["fri".into()] });
        let d = the_day(&l, TODAY);
        assert_eq!(d.commitments, vec![Commitment { name: "Gym".into(), hours: 1.5 }]);
        assert_eq!(d.open_hours, 4.5);
        assert!(d.blocks.iter().all(|b| b.label != "Gym"));
    }

    // -----------------------------------------------------------------------------------------
    // P17: the_day's commitment blocks and window (spec §6.2).
    // -----------------------------------------------------------------------------------------

    /// A confirmed commitment note, written straight into `vault/commitments/`, never re-dumped —
    /// same shape `commitments.rs`'s own tests use.
    fn commitment_note(vault: &Path, file: &str, front: &str) {
        std::fs::create_dir_all(vault.join("commitments")).unwrap();
        std::fs::write(
            vault.join("commitments").join(file),
            format!("---\n{front}---\n\nInvented for a test.\n"),
        )
        .unwrap();
    }

    #[test]
    fn the_day_draws_a_club_as_busy_with_its_title_not_as_class() {
        let v = fixture_full();
        commitment_note(
            &v,
            "chess-club.md",
            "id: cmt_0000000001\ntype: commitment\nkind: club\ntitle: \"Chess Club\"\n\
             meets: [{days: [fri], start: \"16:00\", end: \"17:00\"}]\n\
             source_uid: \"gcal-series:chess\"\nstatus: confirmed\n",
        );
        let l = load(&v, TODAY);
        let d = the_day(&l, TODAY);
        let block = d.blocks.iter().find(|b| b.start == "16:00").expect("the club's block");
        assert_eq!((block.kind.as_str(), block.label.as_str(), block.end.as_str()), ("busy", "Chess Club", "17:00"));
        // R15's exact regression: if the gap walk ever went back to `template_blocks` (which folds
        // commitment spans into its busy list), the club would ALSO paint a generic "class" gap at
        // this span, alongside the titled "busy" block above.
        assert!(!d.blocks.iter().any(|b| b.kind == "class" && b.start == "16:00"), "{:?}", d.blocks);
    }

    #[test]
    fn a_class_commitment_is_drawn_as_class_with_its_title() {
        let v = fixture_full();
        commitment_note(
            &v,
            "extra-lab.md",
            "id: cmt_0000000002\ntype: commitment\nkind: lab\ntitle: \"Extra Lab\"\n\
             meets: [{days: [fri], start: \"10:15\", end: \"10:45\"}]\n\
             source_uid: \"gcal-series:lab\"\nstatus: confirmed\n",
        );
        let l = load(&v, TODAY);
        let d = the_day(&l, TODAY);
        let block = d.blocks.iter().find(|b| b.start == "10:15").expect("the lab's block");
        assert_eq!((block.kind.as_str(), block.label.as_str(), block.end.as_str()), ("class", "Extra Lab", "10:45"));
    }

    #[test]
    fn a_commitment_straddling_the_window_is_clamped_and_one_outside_is_not_drawn() {
        let v = fixture_full();
        // week_template.yaml's window is 08:00-18:00 on Friday.
        commitment_note(
            &v,
            "early-bird.md",
            "id: cmt_0000000003\ntype: commitment\nkind: club\ntitle: \"Early Bird\"\n\
             meets: [{days: [fri], start: \"07:00\", end: \"08:30\"}]\n\
             source_uid: \"gcal-series:early\"\nstatus: confirmed\n",
        );
        commitment_note(
            &v,
            "night-owl.md",
            "id: cmt_0000000004\ntype: commitment\nkind: club\ntitle: \"Night Owl\"\n\
             meets: [{days: [fri], start: \"19:00\", end: \"20:00\"}]\n\
             source_uid: \"gcal-series:night\"\nstatus: confirmed\n",
        );
        let l = load(&v, TODAY);
        let d = the_day(&l, TODAY);
        let block = d.blocks.iter().find(|b| b.label == "Early Bird").expect("the clamped block");
        assert_eq!((block.start.as_str(), block.end.as_str()), ("08:00", "08:30"));
        assert!(d.blocks.iter().all(|b| b.label != "Night Owl"), "wholly outside the window: never drawn");
    }

    /// NEW-1 (re-review of fix round 1): a commitment wholly outside the window leaves no trace
    /// (`commitment_raw`/`commitment_drawn` never record it), so a Google event mirroring it must
    /// not be swallowed by the event de-dup — it is the only visible sign that time is spoken for.
    #[test]
    fn a_google_event_matching_an_out_of_window_commitment_is_still_drawn() {
        let v = fixture_full();
        // week_template.yaml's window is 08:00-18:00 on Friday; this commitment is wholly outside.
        commitment_note(
            &v,
            "night-owl.md",
            "id: cmt_0000000012\ntype: commitment\nkind: club\ntitle: \"Night Owl\"\n\
             meets: [{days: [fri], start: \"19:00\", end: \"20:00\"}]\n\
             source_uid: \"gcal-series:night\"\nstatus: confirmed\n",
        );
        let mut l = load(&v, TODAY);
        let mirror = crate::weekcal::CalEvent {
            title: "Night Owl (calendar copy)".into(),
            start: TODAY.at(19, 0, 0, 0),
            end: TODAY.at(20, 0, 0, 0),
            all_day: false,
        };
        l.cal = WeekCalendar::for_vault(&v, vec![mirror]);
        let d = the_day(&l, TODAY);
        assert!(d.blocks.iter().all(|b| b.label != "Night Owl"), "the commitment itself is still never drawn");
        let event = d.blocks.iter().find(|b| b.label == "Night Owl (calendar copy)").expect("the event still draws");
        assert_eq!((event.kind.as_str(), event.start.as_str(), event.end.as_str()), ("busy", "19:00", "20:00"));
    }

    /// Replaces the copy's `state/calendar.md` with `lines` (snapshot lines, invented).
    fn snapshot_lines(vault: &Path, lines: &[&str]) {
        let mut text = format!("{}\n", crate::calfeed::SNAPSHOT_HEADER);
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        std::fs::write(vault.join("state").join("calendar.md"), text).unwrap();
    }

    fn cal_row(date: &str, start: &str, end: &str, title: &str, all_day: bool) -> CalendarEventRow {
        CalendarEventRow { date: date.into(), start: start.into(), end: end.into(), title: title.into(), all_day }
    }

    /// F-08 (v0.4.3 D1): the horizon views carry every later day's calendar events, row by row;
    /// today's stay in `the_day`, and a day before today shows none.
    #[test]
    fn the_horizon_views_carry_later_days_calendar_events() {
        let v = fixture_full();
        snapshot_lines(
            &v,
            &[
                "- personal · 2026-08-27 10:00–11:00 · Yesterday's thing",
                "- personal · 2026-08-28 14:00–15:00 · Today's thing",
                "- personal · 2026-08-29 10:00–11:00 · Saturday brunch",
                "- personal · 2026-08-31–2026-09-01 (all day) · Long weekend",
                "- personal · 2026-09-03 15:30–17:00 · Seminar",
            ],
        );
        let s = build_state(&v, View::AllActive, TODAY, &zoned(TODAY), None);
        assert_eq!(
            s.calendar_events,
            vec![
                cal_row("2026-08-29", "10:00", "11:00", "Saturday brunch", false),
                cal_row("2026-08-31", "00:00", "00:00", "Long weekend", true),
                cal_row("2026-09-03", "15:30", "17:00", "Seminar", false),
            ]
        );
        assert_eq!(build_state(&v, View::Week, TODAY, &zoned(TODAY), None).calendar_events, s.calendar_events);
        let today = build_state(&v, View::Today, TODAY, &zoned(TODAY), None);
        assert!(today.calendar_events.is_empty());
        assert!(!state_json(&today).contains("\"calendar_events\""), "the today view never carries the key");
        assert!(today.the_day.blocks.iter().any(|b| b.label == "Today's thing"), "today stays the_day's");
    }

    /// F-08: a later day keeps `the_day`'s rule. An event with the exact span of a commitment that
    /// reaches into that day's window is left out (straddling included, by its unclamped span); one
    /// whose commitment lies wholly outside the window stays (NEW-1).
    #[test]
    fn a_later_days_event_matching_a_drawn_commitment_is_left_out() {
        let v = fixture_full();
        // week_template.yaml's window is 08:00-18:00 on Monday 2026-08-31.
        commitment_note(
            &v,
            "inside.md",
            "id: cmt_0000000021\ntype: commitment\nkind: club\ntitle: \"Inside\"\n\
             meets: [{days: [mon], start: \"14:00\", end: \"15:00\"}]\n\
             source_uid: \"gcal-series:inside\"\nstatus: confirmed\n",
        );
        commitment_note(
            &v,
            "straddle.md",
            "id: cmt_0000000022\ntype: commitment\nkind: class\ntitle: \"Straddle\"\n\
             meets: [{days: [mon], start: \"07:30\", end: \"08:45\"}]\n\
             source_uid: \"gcal-series:straddle\"\nstatus: confirmed\n",
        );
        commitment_note(
            &v,
            "outside.md",
            "id: cmt_0000000023\ntype: commitment\nkind: club\ntitle: \"Outside\"\n\
             meets: [{days: [mon], start: \"19:00\", end: \"20:00\"}]\n\
             source_uid: \"gcal-series:outside\"\nstatus: confirmed\n",
        );
        snapshot_lines(
            &v,
            &[
                "- personal · 2026-08-31 07:30–08:45 · Straddle (calendar copy)",
                "- personal · 2026-08-31 14:00–15:00 · Inside (calendar copy)",
                "- personal · 2026-08-31 14:00–15:30 · Inside, longer",
                "- personal · 2026-08-31 19:00–20:00 · Outside (calendar copy)",
                "- personal · 2026-09-01 14:00–15:00 · Tuesday, same hours",
            ],
        );
        let s = build_state(&v, View::AllActive, TODAY, &zoned(TODAY), None);
        assert_eq!(
            s.calendar_events,
            vec![
                cal_row("2026-08-31", "14:00", "15:30", "Inside, longer", false),
                cal_row("2026-08-31", "19:00", "20:00", "Outside (calendar copy)", false),
                cal_row("2026-09-01", "14:00", "15:00", "Tuesday, same hours", false),
            ]
        );
    }

    /// F-08's cost (D1, §8 item 4): the region's bytes for a made-up busy calendar, reported.
    /// Six timed events a day and one all-day event every other day, over the snapshot's 28 days.
    #[test]
    fn the_calendar_events_payload_for_a_busy_calendar_is_reported() {
        let v = fixture_full();
        let mut lines = Vec::new();
        for offset in 0..crate::calfeed::HORIZON_DAYS {
            let day = add_days(TODAY, offset);
            for hour in [8, 10, 12, 14, 16, 19] {
                lines.push(format!("- personal · {day} {hour:02}:00–{:02}:30 · Made-up event at {hour:02}:00 with a longish title", hour + 1));
            }
            if offset % 2 == 0 {
                lines.push(format!("- personal · {day}–{} (all day) · Made-up all-day event", add_days(day, 1)));
            }
        }
        snapshot_lines(&v, &lines.iter().map(String::as_str).collect::<Vec<_>>());
        let s = build_state(&v, View::AllActive, TODAY, &zoned(TODAY), None);
        // 27 later days of six timed events, and an all-day one on each of the 13 later even days.
        assert_eq!(s.calendar_events.len(), 27 * 6 + 13, "every later day of the snapshot, none of today's");
        let bytes = crate::ledger::dumps_value(&serde_json::to_value(&s.calendar_events).unwrap()).len();
        eprintln!("calendar_events: {} rows, {bytes} bytes", s.calendar_events.len());
        assert!(bytes < 64 * 1024, "{bytes} bytes");
    }

    #[test]
    fn a_google_event_identical_to_a_commitment_is_drawn_once() {
        let v = fixture_full();
        commitment_note(
            &v,
            "cs-extra.md",
            "id: cmt_0000000005\ntype: commitment\nkind: class\ntitle: \"CS Extra Session\"\n\
             meets: [{days: [fri], start: \"10:00\", end: \"10:45\"}]\n\
             source_uid: \"gcal-series:extra\"\nstatus: confirmed\n",
        );
        let mut l = load(&v, TODAY);
        let duplicate = crate::weekcal::CalEvent {
            title: "CS Extra Session (calendar copy)".into(),
            start: TODAY.at(10, 0, 0, 0),
            end: TODAY.at(10, 45, 0, 0),
            all_day: false,
        };
        l.cal = WeekCalendar::for_vault(&v, vec![duplicate]);
        let d = the_day(&l, TODAY);
        let matching: Vec<_> = d.blocks.iter().filter(|b| b.start == "10:00" && b.end == "10:45").collect();
        assert_eq!(matching.len(), 1, "one block, not two: {:?}", d.blocks);
        assert_eq!(matching[0].label, "CS Extra Session", "the commitment's own block wins, the event's copy is dropped");
    }

    /// I1: the de-duplication must match the event against the commitment's UNCLAMPED span, not
    /// its clamped, drawn one — otherwise a straddling class that is also on Google (the normal
    /// case, since confirmed commitments come from Google series) draws twice: the commitment
    /// clamped to the window, and the event at its own, now-unmatched, times.
    #[test]
    fn a_google_event_matching_a_straddling_commitments_raw_span_is_drawn_once_clamped() {
        let v = fixture_full();
        // week_template.yaml's window is 08:00-18:00 on Friday; this class starts before it.
        commitment_note(
            &v,
            "early-class.md",
            "id: cmt_0000000009\ntype: commitment\nkind: class\ntitle: \"Early Class\"\n\
             meets: [{days: [fri], start: \"07:30\", end: \"08:45\"}]\n\
             source_uid: \"gcal-series:earlyclass\"\nstatus: confirmed\n",
        );
        let mut l = load(&v, TODAY);
        let duplicate = crate::weekcal::CalEvent {
            title: "Early Class (calendar copy)".into(),
            start: TODAY.at(7, 30, 0, 0),
            end: TODAY.at(8, 45, 0, 0),
            all_day: false,
        };
        l.cal = WeekCalendar::for_vault(&v, vec![duplicate]);
        let d = the_day(&l, TODAY);
        assert!(d.blocks.iter().all(|b| b.label != "Early Class (calendar copy)"), "{:?}", d.blocks);
        let matching: Vec<_> = d.blocks.iter().filter(|b| b.label == "Early Class").collect();
        assert_eq!(matching.len(), 1, "one block, not two: {:?}", d.blocks);
        assert_eq!((matching[0].start.as_str(), matching[0].end.as_str()), ("08:00", "08:45"), "clamped to the window");
    }

    /// M1 (controller ruling): a class in both `week_template.yaml` and `commitments/` with an
    /// EQUAL span is drawn once — the commitment wins, since it carries the title.
    #[test]
    fn a_class_matching_the_template_exactly_is_drawn_once_and_the_commitment_wins() {
        let v = fixture_full();
        // week_template.yaml's Friday has PH 106 at 13:00-13:45.
        commitment_note(
            &v,
            "ph-106-confirmed.md",
            "id: cmt_0000000010\ntype: commitment\nkind: class\ntitle: \"PH 106 (confirmed)\"\n\
             meets: [{days: [fri], start: \"13:00\", end: \"13:45\"}]\n\
             source_uid: \"gcal-series:ph106\"\nstatus: confirmed\n",
        );
        let l = load(&v, TODAY);
        let d = the_day(&l, TODAY);
        let matching: Vec<_> = d.blocks.iter().filter(|b| b.start == "13:00" && b.end == "13:45").collect();
        assert_eq!(matching.len(), 1, "one block, not two: {:?}", d.blocks);
        assert_eq!(matching[0].label, "PH 106 (confirmed)", "the commitment wins, the generic gap is dropped");
    }

    /// M1: an UNEQUAL span (a different end than the template's class) is not deduplicated — both
    /// the template's generic gap and the commitment's own, differently-bounded block are drawn.
    #[test]
    fn a_class_with_an_unequal_span_from_the_template_is_drawn_alongside_it() {
        let v = fixture_full();
        // week_template.yaml's Friday has CS 100 at 12:00-12:50; this commitment ends earlier.
        commitment_note(
            &v,
            "cs-100-early-half.md",
            "id: cmt_0000000011\ntype: commitment\nkind: class\ntitle: \"CS 100 (early half)\"\n\
             meets: [{days: [fri], start: \"12:00\", end: \"12:30\"}]\n\
             source_uid: \"gcal-series:cs100early\"\nstatus: confirmed\n",
        );
        let l = load(&v, TODAY);
        let d = the_day(&l, TODAY);
        assert!(d.blocks.iter().any(|b| b.start == "12:00" && b.end == "12:50" && b.label == "class"), "the template's own gap is unaffected: {:?}", d.blocks);
        assert!(d.blocks.iter().any(|b| b.start == "12:00" && b.end == "12:30" && b.label == "CS 100 (early half)"), "the commitment's own span is drawn too: {:?}", d.blocks);
    }

    #[test]
    fn the_day_uses_the_planning_window() {
        let v = fixture_full();
        commitment_note(
            &v,
            "planning-day.md",
            "id: cmt_0000000006\ntype: commitment\nkind: planning-day\nstatus: confirmed\n\
             window: [{days: [fri], start: \"07:00\", end: \"20:00\"}]\n",
        );
        let l = load(&v, TODAY);
        let d = the_day(&l, TODAY);
        // vault-full's Friday: PH 106 Lecture 09:00-10:00 and Advising appointment 14:00-15:00
        // (state/calendar.md), classes at 12:00-12:50 and 13:00-13:45 (week_template.yaml) — the
        // same shape `the_day_on_the_golden_friday` pins for the template's 08:00-18:00 window,
        // now under the widened 07:00-20:00 one: every block's bounds are checked, not just the
        // first start and last end, so a stray gap at the old 08:00/18:00 boundary would fail this.
        let shape: Vec<(&str, &str, &str, f64)> = d.blocks.iter().map(|b| (b.start.as_str(), b.end.as_str(), b.kind.as_str(), b.hours)).collect();
        assert_eq!(shape, [
            ("07:00", "09:00", "free", 2.0), ("09:00", "10:00", "busy", 1.0), ("10:00", "12:00", "free", 2.0),
            ("12:00", "12:50", "class", 0.83), ("13:00", "13:45", "class", 0.75), ("14:00", "15:00", "busy", 1.0), ("15:00", "20:00", "free", 5.0),
        ]);
    }

    #[test]
    fn ahead_is_a_fortnight_overdue_lands_on_today_and_the_peak_breaks_ties_earliest() {
        let a = ahead(&full(), TODAY);
        assert_eq!(a.buckets.len(), 14);
        assert_eq!((a.buckets[0].date.as_str(), a.buckets[0].hours, a.buckets[0].items), ("2026-08-28", 3.0, 2));
        assert_eq!(a.buckets[3].hours, 2.8);  // GN 103 due 8/31
        assert_eq!(a.buckets[4].hours, 2.5);  // BUI 101 due 9/1
        assert_eq!((a.peak.date.as_str(), a.peak.hours), ("2026-08-28", 3.0));
        assert_eq!(a.undated_hours, 0.0);
        assert_eq!(a.clear_days.len(), 11);
        assert!(a.buckets[1].weekend && a.buckets[2].weekend);
        assert!(a.takeaway.contains("Fri 28 Aug"), "{}", a.takeaway);
    }

    #[test]
    fn ahead_reports_undated_hours_separately() {
        let mut l = full();
        let mut u = l.ranked[0].clone(); u.slug = "u".into(); u.due = None; u.effort_hours = 4.0; u.progress = 0;
        l.ranked.push(u);
        assert_eq!(ahead(&l, TODAY).undated_hours, 4.0);
    }

    #[test]
    fn coming_up_is_the_golden_pages_three_events() {
        let now = TODAY.at(9, 0, 0, 0);
        let events = coming_up(Path::new("tests/fixtures/vault-full"), TODAY, now);
        assert_eq!(events.iter().map(|e| e.when.as_str()).collect::<Vec<_>>(), ["Wed 9/2 16:00", "Fri 9/4 12:00", "Thu 9/10 18:00"]);
        assert_eq!(events[0].title, "Undergraduate Research Symposium");
        assert_eq!(events[0].organizer, "Office of Undergraduate Research");
    }

    // -----------------------------------------------------------------------------------------
    // Task 7: read_approvals, decisions, good_to_know, issues_panel, closed_within,
    // runs_panel, gauge.
    // -----------------------------------------------------------------------------------------

    // Controller ruling R18 (2026-09-02): the fixture's two approval notes carry no
    // `events-digest`; `emit_digest` only creates one *during* a `rank` run, from the roster.
    // A read-only scan of the pristine fixture sees `events_in_digest == 0` — the golden page's
    // "3 in today's digest" is Task 6/`rank`'s doing, not this scan's.
    #[test]
    fn read_approvals_matches_the_golden_header_without_writing() {
        let vault = Path::new("tests/fixtures/vault-full");
        let before = crate::approvals::count_proposals_created(vault, TODAY);
        let ar = read_approvals(vault, TODAY);
        assert_eq!((ar.pending, ar.oldest_days, ar.events_in_digest, ar.awaiting_calendar, ar.snoozed), (2, 1, 0, 0, 0));
        assert_eq!(ar.amendments.len(), 1);
        assert_eq!((ar.amendments[0].proposal.as_str(), ar.amendments[0].urgency.as_str(), ar.amendments[0].age_days), ("amend-ph-106-due", "increases", 0));
        assert_eq!(crate::approvals::count_proposals_created(vault, TODAY), before, "read-only");
        assert_eq!(ar.cards.len(), 2, "one task proposal and one amendment; the digest is a header count, not a card");
        assert!(ar.cards.windows(2).all(|w| w[0].first_proposed_at <= w[1].first_proposed_at), "ordered by first_proposed_at");
    }

    #[test]
    fn decisions_carries_the_budget_and_the_hidden_amendment_count() {
        let vault = Path::new("tests/fixtures/vault-full");
        let l = full();
        let ar = read_approvals(vault, TODAY);
        let d = decisions(vault, TODAY, &ar, &l.planning);
        assert_eq!((d.budget_total, d.budget_used, d.budget_remaining), (15, crate::approvals::count_proposals_created(vault, TODAY), 15 - crate::approvals::count_proposals_created(vault, TODAY)));
        assert_eq!(d.hidden_amendments, 0);
        assert!(d.empty_text.is_none());
    }

    #[test]
    fn empty_rails_say_so_by_name() {
        let vault = Path::new("tests/fixtures/vault-full");
        assert!(good_to_know(vault).is_empty());
        let ip = issues_panel(vault);
        assert_eq!((ip.open_count, ip.empty_text.as_deref()), (0, Some(EMPTY_TEXT.issues)));
    }

    fn plant_heads_up(vault: &Path, key: Option<&str>, body: &str) {
        let ctx = crate::write::WriteContext::new("agent:knowlu.test", "local-runner");
        let item = crate::info::NewInfo {
            title: "A heads-up", kind: "heads-up", body, opened_by: "agent:knowlu.test", close_key: key, expires: None,
        };
        crate::info::open_info(vault, &item, &ctx, None, None).unwrap();
    }

    fn scratch_vault(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("qo-surface-l7-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_source_heads_up_with_an_empty_body_gives_empty_text_not_a_panic() {
        let vault = scratch_vault("empty-body");
        plant_heads_up(&vault, Some("gmail-source:quiet"), "");
        let ip = issues_panel(&vault);
        assert_eq!(ip.sources.len(), 1);
        assert_eq!(ip.sources[0].text, "");
        assert_eq!((ip.open_count, ip.empty_text), (1, None));
        assert!(good_to_know(&vault).is_empty());
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn a_heads_up_whose_key_has_no_listed_prefix_stays_in_good_to_know() {
        let vault = scratch_vault("unlisted");
        plant_heads_up(&vault, Some("something-else:x"), "Not a source.");
        plant_heads_up(&vault, None, "No key at all.");
        assert!(issues_panel(&vault).sources.is_empty());
        assert_eq!(good_to_know(&vault).len(), 2);
        let _ = std::fs::remove_dir_all(&vault);
    }

    // The brief's sketch of this test built the day file by hand (`format!("{day}.jsonl")`), which
    // trips `ledger::tests::only_this_module_opens_ledger_files` — `.jsonl` names a ledger file
    // directly, and that guard exists precisely so only `ledger.rs` ever spells the extension.
    // `cli.rs`'s `a_record_from_the_future_warns_and_names_the_device` is the established pattern
    // for planting a journal record at an exact `ts`: `NewRecord` + `make_record` + `append`.
    #[test]
    fn closed_this_week_reads_the_journal_and_marks_who() {
        let dir = std::env::temp_dir().join(format!("qo-closed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // The notes the records name (S-02: a row is read from its note; an approval card is never one).
        std::fs::create_dir_all(dir.join("tasks")).unwrap();
        for (rel, front) in [
            ("tasks/a.md", "status: done\nprogress: 100"),
            ("tasks/b.md", "status: done"),
            ("tasks/c.md", "status: done"),
            ("tasks/d.md", "status: active\nprogress: 40"),
        ] {
            std::fs::write(dir.join(rel), format!("---\n{front}\n---\n\nbody\n")).unwrap();
        }
        let mut journal = crate::journal::Journal::new(&dir);

        let mut plant = |mut spec: crate::journal::NewRecord, ts: &str| {
            spec.ts = Some(ts.to_string());
            spec.device = Some("d".to_string());
            let mut rec = crate::journal::make_record(spec).unwrap();
            journal.append(&mut rec).unwrap();
        };

        let mut a = crate::journal::NewRecord::new("set", "tasks/a.md", "quinn", "dashboard");
        a.id = Some("task_aaaaaaaaaa");
        a.field = Some("progress");
        a.old = serde_json::json!(60);
        a.new = serde_json::json!(100);
        plant(a, "2026-08-27T15:00:00.000Z");

        let mut b = crate::journal::NewRecord::new("set", "tasks/b.md", "agent:coursework.vhl", "local-runner");
        b.id = Some("task_bbbbbbbbbb");
        b.field = Some("status");
        b.old = serde_json::json!("active");
        b.new = serde_json::json!("done");
        plant(b, "2026-08-27T16:00:00.000Z");

        // A `system:*` close is neither the student's nor an agent's.
        let mut c = crate::journal::NewRecord::new("set", "tasks/c.md", "system:approvals", "cli");
        c.id = Some("task_cccccccccc");
        c.field = Some("status");
        c.old = serde_json::json!("active");
        c.new = serde_json::json!("done");
        plant(c, "2026-08-27T17:00:00.000Z");

        let mut d = crate::journal::NewRecord::new("set", "tasks/d.md", "quinn", "dashboard");
        d.id = Some("task_dddddddddd");
        d.field = Some("progress");
        d.old = serde_json::json!(10);
        d.new = serde_json::json!(40);
        plant(d, "2026-08-27T18:00:00.000Z");

        drop(plant);
        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(closed.iter().map(|c| (c.path.as_str(), c.mark.as_str())).collect::<Vec<_>>(), [("tasks/a.md", "me"), ("tasks/b.md", "agent"), ("tasks/c.md", "system")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// O1 T2a (T7a makes it pass): a row offers Undo only when the completion agent closed the note
    /// and the note still reads `status: done` at that path. The student's close, another agent's
    /// close, and a completion close the student has since archived do not. One the student has
    /// since set back to `active` is re-opened, so it is not listed at all (S-02).
    #[test]
    fn closed_this_week_flags_undo_only_for_a_live_completion_close() {
        let dir = std::env::temp_dir().join(format!("qo-closed-undo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tasks")).unwrap();
        let mut journal = crate::journal::Journal::new(&dir);
        let rows = [
            ("a", crate::completion::ACTOR, "done"),
            ("b", "student", "done"),
            ("c", "agent:knowlu.mail", "done"),
            ("d", crate::completion::ACTOR, "active"),
            ("e", crate::completion::ACTOR, "archived"),
        ];
        for (n, (stem, actor, now_reads)) in rows.iter().enumerate() {
            std::fs::write(
                dir.join("tasks").join(format!("{stem}.md")),
                format!("---\ntitle: \"Row {stem}\"\nstatus: {now_reads}\n---\n\nbody\n"),
            )
            .unwrap();
            let rel = format!("tasks/{stem}.md");
            let mut spec = crate::journal::NewRecord::new("set", &rel, actor, "dashboard");
            spec.id = Some("task_aaaaaaaaaa");
            spec.field = Some("status");
            spec.old = serde_json::json!("active");
            spec.new = serde_json::json!("done");
            spec.ts = Some(format!("2026-08-27T1{n}:00:00.000Z"));
            spec.device = Some("d".to_string());
            journal.append(&mut crate::journal::make_record(spec).unwrap()).unwrap();
        }
        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(
            closed.iter().map(|c| (c.path.as_str(), c.undo)).collect::<Vec<_>>(),
            [
                ("tasks/a.md", true),
                ("tasks/b.md", false),
                ("tasks/c.md", false),
                ("tasks/e.md", false),
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One journal record at an exact `ts` (the `NewRecord` + `make_record` + `append` pattern above).
    fn plant_record(journal: &mut crate::journal::Journal, op: &str, path: &str, field: Option<&str>, new: serde_json::Value, ts: &str) {
        let mut spec = crate::journal::NewRecord::new(op, path, "student", "dashboard");
        spec.field = field;
        spec.new = new;
        spec.ts = Some(ts.to_string());
        spec.device = Some("d".to_string());
        journal.append(&mut crate::journal::make_record(spec).unwrap()).unwrap();
    }

    fn closed_vault(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("qo-closed-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for folder in ["tasks", "approvals", "archive", "commitments"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
        }
        dir
    }

    fn closed_note(vault: &Path, rel: &str, front: &str) {
        std::fs::write(vault.join(rel), format!("---\n{front}\n---\n\nbody\n")).unwrap();
    }

    /// S-02/H-13/F-19: the Done list holds closed tasks only, never an approval card or a
    /// commitment, each with its own `title:` and its `course:` as an open row carries them, read
    /// where the note lives now (a deleted task is read in `archive/`). A blank or absent course is
    /// left out of the JSON, never `null`.
    #[test]
    fn closed_rows_are_tasks_only_each_with_its_title_and_class() {
        let dir = closed_vault("tasks-only");
        let mut journal = crate::journal::Journal::new(&dir);
        closed_note(&dir, "tasks/lab-3.md", "id: task_aaaaaaaaaa\ntitle: \"Lab 3: Kinematics\"\ncourse: \"PHY 101\"\nstatus: done");
        plant_record(&mut journal, "set", "tasks/lab-3.md", Some("status"), serde_json::json!("done"), "2026-08-27T10:00:00.000Z");
        closed_note(&dir, "tasks/reading-2.md", "id: task_bbbbbbbbbb\ncourse: \"\"\nprogress: 100\nstatus: done");
        plant_record(&mut journal, "set", "tasks/reading-2.md", Some("progress"), serde_json::json!(100), "2026-08-27T11:00:00.000Z");
        // A task deleted into `archive/` under a free name: listed, read where it settled. It still
        // reads `status: active`, but nothing in `archive/` is on the open list, so it is not re-opened.
        closed_note(&dir, "archive/essay-2.md", "id: task_cccccccccc\ntitle: \"Essay draft\"\ncourse: \"ENG 102\"\nstatus: active");
        plant_record(&mut journal, "delete", "tasks/essay.md", None, serde_json::json!("archive/essay-2.md"), "2026-08-27T12:00:00.000Z");
        // An approval card settled by the delete path, and one already in `archive/` set archived.
        closed_note(&dir, "archive/amend-lab-3.md", "id: appr_dddddddddd\ntype: approval\ntitle: \"Move Lab 3\"\nstatus: executed");
        plant_record(&mut journal, "delete", "approvals/amend-lab-3.md", None, serde_json::json!("archive/amend-lab-3.md"), "2026-08-27T13:00:00.000Z");
        closed_note(&dir, "archive/task-quiz.md", "id: appr_eeeeeeeeee\ntype: approval\ntitle: \"Add Quiz\"\nstatus: archived");
        plant_record(&mut journal, "set", "archive/task-quiz.md", Some("status"), serde_json::json!("archived"), "2026-08-27T14:00:00.000Z");
        // A commitment deleted into `archive/`, and one marked done where it lives.
        closed_note(&dir, "archive/club.md", "id: cmt_ffffffffff\ntype: commitment\ntitle: \"Club\"\nstatus: declined");
        plant_record(&mut journal, "delete", "commitments/club.md", None, serde_json::json!("archive/club.md"), "2026-08-27T15:00:00.000Z");
        closed_note(&dir, "commitments/shift.md", "id: cmt_0000000000\ntitle: \"Shift\"\nstatus: done");
        plant_record(&mut journal, "set", "commitments/shift.md", Some("status"), serde_json::json!("done"), "2026-08-27T16:00:00.000Z");

        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(
            closed.iter().map(|c| (c.path.as_str(), c.title.as_str(), c.course.as_deref())).collect::<Vec<_>>(),
            [
                ("tasks/lab-3.md", "Lab 3: Kinematics", Some("PHY 101")),
                ("tasks/reading-2.md", "reading-2", None),
                ("tasks/essay.md", "Essay draft", Some("ENG 102")),
            ]
        );
        let json = serde_json::to_value(&closed).unwrap();
        assert_eq!(json[0]["course"], serde_json::json!("PHY 101"));
        assert!(json[1].as_object().unwrap().get("course").is_none(), "no class: the key is left out, never null: {}", json[1]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A task re-opened after it closed is not listed: by a later `status: active` record, or by
    /// the note reading `status: active` in `tasks/` now (back on the open list). Closed again later, it is listed once, at its later
    /// close (its place in the list and its `when` are that close's).
    #[test]
    fn a_reopened_task_is_not_listed() {
        let dir = closed_vault("reopened");
        let mut journal = crate::journal::Journal::new(&dir);
        let done = || serde_json::json!("done");
        closed_note(&dir, "tasks/a.md", "title: \"A\"\nstatus: active");
        plant_record(&mut journal, "set", "tasks/a.md", Some("status"), done(), "2026-08-27T10:00:00.000Z");
        plant_record(&mut journal, "set", "tasks/a.md", Some("status"), serde_json::json!("active"), "2026-08-27T11:00:00.000Z");
        // Set back by hand: no record, but the note reads open.
        closed_note(&dir, "tasks/b.md", "title: \"B\"\nstatus: active");
        plant_record(&mut journal, "set", "tasks/b.md", Some("status"), done(), "2026-08-27T12:00:00.000Z");
        closed_note(&dir, "tasks/c.md", "title: \"C\"\nstatus: done");
        plant_record(&mut journal, "set", "tasks/c.md", Some("status"), done(), "2026-08-27T13:00:00.000Z");
        plant_record(&mut journal, "set", "tasks/c.md", Some("status"), serde_json::json!("active"), "2026-08-27T14:00:00.000Z");
        closed_note(&dir, "tasks/d.md", "title: \"D\"\nstatus: done");
        plant_record(&mut journal, "set", "tasks/d.md", Some("status"), done(), "2026-08-27T15:00:00.000Z");
        plant_record(&mut journal, "set", "tasks/c.md", Some("status"), done(), "2026-08-27T16:00:00.000Z");

        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(closed.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["D", "C"]);
        assert_eq!(closed[1].when, local_stamp(&dir, "2026-08-27T16:00:00.000Z"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A task closed, then deleted into `archive/`, then closed again there is one row, keyed by
    /// the path it first closed under and read where it lives now; a re-open recorded at the new
    /// path takes it off the list.
    #[test]
    fn a_closed_task_that_moved_is_one_row_read_where_it_lives() {
        let dir = closed_vault("moved");
        let mut journal = crate::journal::Journal::new(&dir);
        closed_note(&dir, "archive/e-2.md", "title: \"E\"\nstatus: archived");
        plant_record(&mut journal, "set", "tasks/e.md", Some("status"), serde_json::json!("done"), "2026-08-27T10:00:00.000Z");
        plant_record(&mut journal, "delete", "tasks/e.md", None, serde_json::json!("archive/e-2.md"), "2026-08-27T11:00:00.000Z");
        plant_record(&mut journal, "set", "archive/e-2.md", Some("status"), serde_json::json!("archived"), "2026-08-27T12:00:00.000Z");
        closed_note(&dir, "archive/f.md", "title: \"F\"\nstatus: active");
        plant_record(&mut journal, "set", "tasks/f.md", Some("status"), serde_json::json!("done"), "2026-08-27T13:00:00.000Z");
        plant_record(&mut journal, "move", "tasks/f.md", None, serde_json::json!("archive/f.md"), "2026-08-27T14:00:00.000Z");
        plant_record(&mut journal, "set", "archive/f.md", Some("status"), serde_json::json!("active"), "2026-08-27T15:00:00.000Z");

        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(closed.iter().map(|c| (c.path.as_str(), c.title.as_str())).collect::<Vec<_>>(), [("tasks/e.md", "E")]);
        assert_eq!(closed[0].when, local_stamp(&dir, "2026-08-27T12:00:00.000Z"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Rows are in the order of each note's latest close: a listed task closed again later (here
    /// deleted after its tick) moves to that close, so the list stays in date order.
    #[test]
    fn a_later_close_moves_the_row_to_that_close() {
        let dir = closed_vault("latest");
        let mut journal = crate::journal::Journal::new(&dir);
        closed_note(&dir, "archive/a.md", "title: \"A\"\nstatus: done");
        plant_record(&mut journal, "set", "tasks/a.md", Some("status"), serde_json::json!("done"), "2026-08-27T10:00:00.000Z");
        closed_note(&dir, "tasks/b.md", "title: \"B\"\nstatus: done");
        plant_record(&mut journal, "set", "tasks/b.md", Some("status"), serde_json::json!("done"), "2026-08-27T11:00:00.000Z");
        plant_record(&mut journal, "delete", "tasks/a.md", None, serde_json::json!("archive/a.md"), "2026-08-27T12:00:00.000Z");

        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(closed.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["B", "A"]);
        assert_eq!(closed[1].when, local_stamp(&dir, "2026-08-27T12:00:00.000Z"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A new task created at the path a listed task was deleted from is its own row: the old row
    /// stays with the note in `archive/`, and the new note's close and re-open are about the new
    /// note only.
    #[test]
    fn a_new_task_at_a_deleted_tasks_path_is_its_own_row() {
        let dir = closed_vault("reused");
        let mut journal = crate::journal::Journal::new(&dir);
        let done = || serde_json::json!("done");
        closed_note(&dir, "archive/read-ch-3.md", "title: \"Read ch 3\"\ncourse: \"PHY 101\"\nstatus: done");
        plant_record(&mut journal, "set", "tasks/read-ch-3.md", Some("status"), done(), "2026-08-27T10:00:00.000Z");
        plant_record(&mut journal, "delete", "tasks/read-ch-3.md", None, serde_json::json!("archive/read-ch-3.md"), "2026-08-27T11:00:00.000Z");
        closed_note(&dir, "tasks/read-ch-3.md", "title: \"Read ch 3\"\ncourse: \"ENG 102\"\nstatus: done");
        plant_record(&mut journal, "create", "tasks/read-ch-3.md", None, serde_json::Value::Null, "2026-08-27T12:00:00.000Z");
        plant_record(&mut journal, "set", "tasks/read-ch-3.md", Some("status"), done(), "2026-08-27T13:00:00.000Z");

        let rows = |journal: &mut crate::journal::Journal| {
            closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, journal).into_iter().map(|c| (c.title, c.course)).collect::<Vec<_>>()
        };
        let row = |course: &str| ("Read ch 3".to_string(), Some(course.to_string()));
        assert_eq!(rows(&mut journal), [row("PHY 101"), row("ENG 102")]);
        // Re-opening the new task takes only its own row off.
        plant_record(&mut journal, "set", "tasks/read-ch-3.md", Some("status"), serde_json::json!("active"), "2026-08-27T14:00:00.000Z");
        closed_note(&dir, "tasks/read-ch-3.md", "title: \"Read ch 3\"\ncourse: \"ENG 102\"\nstatus: active");
        assert_eq!(rows(&mut journal), [row("PHY 101")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// F-20 (v0.4.3, D5): `closed_tasks` reaches back 120 days in `State`'s row shape, Undo
    /// included, while `State` keeps its 7 days. A close 119 days back is listed; one 121 days back
    /// is not.
    #[test]
    fn closed_tasks_reaches_back_a_term_and_state_keeps_its_week() {
        let dir = closed_vault("term");
        let mut journal = crate::journal::Journal::new(&dir);
        let back = |days: i64| format!("{}T10:00:00.000Z", crate::scheduling::add_days(TODAY, -days));
        for (stem, days) in [("old", 121), ("term", 119), ("month", 30), ("week", 3)] {
            closed_note(&dir, &format!("tasks/{stem}.md"), &format!("title: \"{stem}\"\nstatus: done"));
            if stem == "month" {
                // The completion agent's close, still `status: done`: Undo is offered a month on.
                let rel = "tasks/month.md".to_string();
                let mut spec = crate::journal::NewRecord::new("set", &rel, crate::completion::ACTOR, "dashboard");
                spec.field = Some("status");
                spec.old = serde_json::json!("active");
                spec.new = serde_json::json!("done");
                spec.ts = Some(back(days));
                spec.device = Some("d".to_string());
                journal.append(&mut crate::journal::make_record(spec).unwrap()).unwrap();
            } else {
                plant_record(&mut journal, "set", &format!("tasks/{stem}.md"), Some("status"), serde_json::json!("done"), &back(days));
            }
        }
        let now = TODAY.at(9, 0, 0, 0).to_zoned(jiff::tz::TimeZone::UTC).unwrap();

        let older = closed_tasks(&dir, &now);
        assert_eq!(older.iter().map(|c| (c.title.as_str(), c.undo)).collect::<Vec<_>>(), [("term", false), ("month", true), ("week", false)]);
        assert_eq!(older[1].when, local_stamp(&dir, &back(30)));

        let state = build_state(&dir, View::Today, TODAY, &now, None);
        assert_eq!(state.closed_this_week.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["week"]);
        assert_eq!(state.closed_this_week, closed_within(&dir, now.datetime(), 7, &mut journal));
        assert_eq!(serde_json::to_value(&state.closed_this_week[0]).unwrap(), serde_json::to_value(&older[2]).unwrap(), "the same row shape");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Ruling 11: the action log's "me" and the delta's "you" are the vault's human under either
    /// token; an `agent:` actor is still neither.
    #[test]
    fn a_student_action_reads_as_me_and_you() {
        let dir = std::env::temp_dir().join(format!("qo-student-me-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tasks")).unwrap();
        for stem in ["s", "q", "g"] {
            std::fs::write(dir.join("tasks").join(format!("{stem}.md")), "---\nstatus: done\n---\n\nbody\n").unwrap();
        }
        let mut journal = crate::journal::Journal::new(&dir);
        for (path, actor, field, new, ts) in [
            ("tasks/s.md", "student", "progress", serde_json::json!(100), "2026-08-27T15:00:00.000Z"),
            ("tasks/q.md", "quinn", "status", serde_json::json!("done"), "2026-08-27T16:00:00.000Z"),
            ("tasks/g.md", "agent:coursework.vhl", "progress", serde_json::json!(100), "2026-08-27T17:00:00.000Z"),
        ] {
            let mut spec = crate::journal::NewRecord::new("set", path, actor, "dashboard");
            spec.id = Some("task_aaaaaaaaaa");
            spec.field = Some(field);
            spec.new = new;
            spec.ts = Some(ts.to_string());
            spec.device = Some("d".to_string());
            journal.append(&mut crate::journal::make_record(spec).unwrap()).unwrap();
        }
        let closed = closed_within(&dir, TODAY.at(9, 0, 0, 0), 7, &mut journal);
        assert_eq!(
            closed.iter().map(|c| (c.path.as_str(), c.mark.as_str())).collect::<Vec<_>>(),
            [("tasks/s.md", "me"), ("tasks/q.md", "me"), ("tasks/g.md", "agent")]
        );
        let d = delta(&dir, TODAY.at(9, 0, 0, 0), Some("2026-08-27T00:00:00.000Z"), &mut journal);
        assert_eq!(d.summary, "1 progress set by agent · 1 progress set by you · 1 status set by you");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn runs_panel_says_in_words_when_nothing_ran_and_gauge_has_no_history() {
        let vault = Path::new("tests/fixtures/vault-full");
        let now: jiff::Timestamp = "2026-08-28T14:00:00Z".parse().unwrap();
        let rp = runs_panel(vault, now);
        assert!(rp.recent.is_empty() || rp.recent.iter().all(|r| !r.run_id.is_empty()));
        assert!(!rp.expected.is_empty(), "runners.yaml declares two runners; each due slot gets a row");
        assert!(rp.expected.iter().all(|e| ["seen", "late", "missing", "crashed"].contains(&e.status.as_str())));
        let g = gauge(vault, now);
        assert_eq!((g.points.len(), g.direction.as_str()), (0, "no-history"));
    }

    /// Plan 2 Task 8: `coursework` is a runner with its own name, and RUNS must not confuse it
    /// with the slot's rank run. Both appear in `recent` under the names they were written
    /// with; `expected` names only the runners `config/runners.yaml` declares, so a coursework
    /// run is never scored `late` or `missing` against a schedule it does not have; and a
    /// coursework WARN still counts toward `warn_count`, because a dead vendor session is a
    /// thing to see.
    #[test]
    fn runs_panel_keeps_coursework_and_the_slot_run_apart() {
        let dir = std::env::temp_dir().join(format!("qo-cwruns-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("state").join("runs")).unwrap();
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::copy(
            Path::new("tests/fixtures/vault-full/config/runners.yaml"),
            dir.join("config").join("runners.yaml"),
        )
        .unwrap();

        let ts: jiff::Timestamp = "2026-08-28T12:00:00Z".parse().unwrap();
        let local_id = crate::runs::start_run(&dir, "local", Some(ts), Some("d"), None);
        crate::runs::end_run(&dir, &local_id, "ok", "today.md refreshed", 0, Some(ts), None, &[], Some("local"));
        let cw_id = crate::runs::start_run(&dir, "coursework", Some(ts), Some("d"), None);
        crate::runs::end_run(
            &dir,
            &cw_id,
            "WARN",
            "coursework (2 assignments; 0 created, 0 updated; vhl: fetch failed)",
            0,
            Some(ts),
            None,
            &[],
            Some("coursework"),
        );

        let now: jiff::Timestamp = "2026-08-28T14:00:00Z".parse().unwrap();
        let rp = runs_panel(&dir, now);
        let mut runners: Vec<&str> = rp.recent.iter().map(|r| r.runner.as_str()).collect();
        runners.sort();
        assert_eq!(runners, vec!["coursework", "local"], "both rows, under the names written");
        // `expected` is the SCHEDULE, and coursework has none: runners.yaml declares two.
        let mut expected: Vec<&str> = rp.expected.iter().map(|e| e.runner.as_str()).collect();
        expected.sort();
        expected.dedup();
        assert_eq!(expected, vec!["cloud", "local"], "coursework must never be scored against a schedule");
        assert!(rp.warn_count >= 1, "a coursework WARN is still a thing to see");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Plan 2 Task 7: the trend itself. Three runs, runway falling 2 and deficit rising 1, is
    /// `losing` — `d = (runway_b - runway_a) - (deficit_b - deficit_a)` = -2 - 1 = -3, past the
    /// -0.5 band. The counts arrive as `deficit_hours_x10`, tenths in an i64, and come back out
    /// as `deficit_hours` in real hours; a test that never crosses that boundary would not
    /// notice the division going missing.
    #[test]
    fn gauge_reads_three_planted_runs_and_calls_a_falling_runway_losing() {
        let dir = std::env::temp_dir().join(format!("qo-gauge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("state").join("runs")).unwrap();

        // runway 9 -> 8 -> 7, deficit 0.0h -> 0.5h -> 1.0h.
        for (day, runway, dx10, must) in
            [("2026-08-26", 9i64, 0i64, 1i64), ("2026-08-27", 8, 5, 2), ("2026-08-28", 7, 10, 3)]
        {
            let ts: jiff::Timestamp = format!("{day}T12:00:00Z").parse().unwrap();
            let run_id = crate::runs::start_run(&dir, "local", Some(ts), Some("d"), None);
            crate::runs::add_step(
                &dir,
                &run_id,
                "tasks",
                "ok",
                &[("active", 5), ("unreadable", 0), ("runway_days", runway), ("deficit_hours_x10", dx10), ("must_count", must)],
                "",
                Some(ts),
            );
        }

        let now: jiff::Timestamp = "2026-08-28T14:00:00Z".parse().unwrap();
        let g = gauge(&dir, now);
        assert_eq!(g.points.len(), 3, "one point per run, oldest first");
        assert_eq!(g.points.iter().map(|p| p.runway_days).collect::<Vec<_>>(), vec![9, 8, 7]);
        assert_eq!(g.points.iter().map(|p| p.deficit_hours).collect::<Vec<_>>(), vec![0.0, 0.5, 1.0]);
        assert_eq!(g.points.iter().map(|p| p.must_count).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(g.points[0].date, "2026-08-26");
        assert_eq!(g.direction, "losing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R15 (approvals.rs:1247-1268): a `snoozed` note whose `snooze_until` has already arrived is
    /// woken in place by the pass, so the read model counts it pending too — never `snoozed`.
    #[test]
    fn read_approvals_wakes_a_past_due_snooze_in_place() {
        let dir = std::env::temp_dir().join(format!("qo-approvals-snooze-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("approvals")).unwrap();
        let note = "---\ntype: approval\nkind: task\ntitle: \"Snoozed thing\"\nstatus: snoozed\nproposed_at: 2026-08-20\nfirst_proposed_at: 2026-08-20\nsnooze_until: 2026-08-27\n---\n\nBody.\n";
        crate::pystr::write_text(&dir.join("approvals").join("snoozed-thing.md"), note).unwrap();
        let ar = read_approvals(&dir, TODAY); // TODAY is 2026-08-28; snooze_until is yesterday.
        assert_eq!((ar.pending, ar.snoozed, ar.cards.len()), (1, 0, 1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R16 (approvals.rs:1270-1292): a pending note whose `expires` has already passed is what the
    /// pass expires and archives next run — the read model excludes it rather than showing a card
    /// for a note about to disappear.
    #[test]
    fn read_approvals_excludes_a_pending_note_whose_expires_has_passed() {
        let dir = std::env::temp_dir().join(format!("qo-approvals-expired-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("approvals")).unwrap();
        let note = "---\ntype: approval\nkind: task\ntitle: \"Expired thing\"\nstatus: pending\nproposed_at: 2026-08-20\nfirst_proposed_at: 2026-08-20\nexpires: 2026-08-27\n---\n\nBody.\n";
        crate::pystr::write_text(&dir.join("approvals").join("expired-thing.md"), note).unwrap();
        let ar = read_approvals(&dir, TODAY); // TODAY is 2026-08-28; expires was yesterday.
        assert_eq!((ar.pending, ar.cards.len()), (0, 0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R17 (approvals.rs:1296-1335): `events_in_digest` counts a digest's `events:` payload
    /// (`proposal_weight`), never becomes a card, but still feeds `oldest` like any other pending
    /// note — a controller-ruled correction (R18) to the brief's first sketch, which `continue`d
    /// past digests before touching `oldest`. R19: a digest-only queue (no cards at all) must not
    /// read as "Queue clear" — three events in today's digest are three decisions, not zero.
    #[test]
    fn read_approvals_counts_the_digest_in_the_header_never_as_a_card() {
        let digest = "---\ntype: approval\nkind: events-digest\ntitle: \"Events \u{2014} 2026-08-27\"\nstatus: pending\nproposed_at: 2026-08-27\nfirst_proposed_at: 2026-08-27\nexpires: 2026-09-10\nsnooze_until: null\ncreated_by: events\nevents:\n  - uid: \"engage:1\"\n    summary: \"AI Club Kickoff\"\n    start: 2026-08-29T18:00\n    end: 2026-08-29T19:00\n    location: \"Ferg 348\"\n  - uid: \"engage:2\"\n    summary: \"Career Fair\"\n    start: 2026-08-30T10:00\n    end: 2026-08-30T14:00\n    location: \"Coleman Coliseum\"\n  - uid: \"engage:3\"\n    summary: \"Study Abroad Info Session\"\n    start: 2026-08-31T15:00\n    end: 2026-08-31T16:00\n    location: \"Ten Hoor 106\"\n---\n\n**3 events worth a look.** Tick the ones you want on your calendar, then Approve. Anything left unticked is declined.\n\n- [ ] Sat 8/29 18:00 \u{b7} AI Club Kickoff \u{b7} Ferg 348 \u{b7} `engage:1`\n- [ ] Sun 8/30 10:00 \u{b7} Career Fair \u{b7} Coleman Coliseum \u{b7} `engage:2`\n- [ ] Mon 8/31 15:00 \u{b7} Study Abroad Info Session \u{b7} Ten Hoor 106 \u{b7} `engage:3`\n";

        let dir = std::env::temp_dir().join(format!("qo-approvals-digest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("approvals")).unwrap();
        crate::pystr::write_text(&dir.join("approvals").join("events-digest-2026-08-27.md"), digest).unwrap();
        let task = "---\ntype: approval\nkind: task\ntitle: \"Something\"\nstatus: pending\nsource_uid: \"gmail:xyz\"\nproposed_at: 2026-08-28\nfirst_proposed_at: 2026-08-28\nexpires: 2026-09-30\nsnooze_until: null\ncreated_by: gmail\n---\n\nBody text.\n";
        crate::pystr::write_text(&dir.join("approvals").join("task-something.md"), task).unwrap();

        let ar = read_approvals(&dir, TODAY);
        assert_eq!(ar.events_in_digest, 3);
        assert_eq!(ar.pending, 1);
        assert_eq!(ar.cards.len(), 1, "the digest is a header count, not a card");
        assert_eq!(ar.oldest_days, 1, "the digest's first_proposed_at (8/27) is older than the task's (8/28)");
        let _ = std::fs::remove_dir_all(&dir);

        let l = full();

        // R19: only the digest pending (no cards at all) — `empty_text` must not fire.
        let digest_only = std::env::temp_dir().join(format!("qo-approvals-digest-only-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&digest_only);
        std::fs::create_dir_all(digest_only.join("approvals")).unwrap();
        crate::pystr::write_text(&digest_only.join("approvals").join("events-digest-2026-08-27.md"), digest).unwrap();
        let ar_digest_only = read_approvals(&digest_only, TODAY);
        assert_eq!((ar_digest_only.cards.len(), ar_digest_only.events_in_digest), (0, 3));
        let d_digest_only = decisions(&digest_only, TODAY, &ar_digest_only, &l.planning);
        assert!(d_digest_only.empty_text.is_none(), "3 events in today's digest are 3 decisions, not a clear queue");
        let _ = std::fs::remove_dir_all(&digest_only);

        // Neither cards nor a digest: genuinely clear.
        let clear = std::env::temp_dir().join(format!("qo-approvals-clear-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&clear);
        std::fs::create_dir_all(clear.join("approvals")).unwrap();
        let ar_clear = read_approvals(&clear, TODAY);
        assert_eq!((ar_clear.cards.len(), ar_clear.events_in_digest), (0, 0));
        let d_clear = decisions(&clear, TODAY, &ar_clear, &l.planning);
        assert!(d_clear.empty_text.is_some());
        let _ = std::fs::remove_dir_all(&clear);
    }

    /// T15.0 (email spec D21, §5.2, §6.2): a mail card's `from`, `mail_date` and `evidence` reach
    /// the deck as the literals the card writer wrote (`mail/text.rs`'s `source_lines`, through
    /// `write::to_literal`): a colon, a quote and markup stay text, and the change's own nested
    /// `from` is not the sender.
    #[test]
    fn a_mail_card_carries_its_from_mail_date_and_evidence_as_literals() {
        let dir = std::env::temp_dir().join(format!("qo-approvals-mail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("approvals")).unwrap();
        let lit = |s: &str| crate::write::to_literal(&serde_yaml_ng::Value::String(s.to_string()));
        let (from, day) = ("Dr. Ada Byron <ada@uni.example>", "2026-08-27");
        let quote = "Essay 2: now due \"Monday\" <img src=x onerror=alert(1)>";
        let card = format!(
            "---\ntype: approval\nkind: amend\ntitle: {}\nstatus: pending\ntarget: tasks/essay-2.md\n\
             proposed_at: 2026-08-27\nfirst_proposed_at: 2026-08-27\nexpires: null\nsnooze_until: null\n\
             created_by: mail\nsource_uid: {}\nfrom: {}\nmail_date: {}\nevidence: {}\nchanges:\n  due:\n    \
             from: 2026-09-01\n    to: 2026-09-07\n---\n\n**Why proposed:** The instructor moved it\n",
            lit("Email changed due for Essay 2"),
            lit("mail:abc:0"),
            lit(from),
            lit(day),
            lit(quote),
        );
        crate::pystr::write_text(&dir.join("approvals").join("amend-essay-2-due.md"), &card).unwrap();
        let ar = read_approvals(&dir, TODAY);
        assert_eq!(ar.cards.len(), 1);
        let v = serde_json::to_value(&ar.cards[0]).unwrap();
        assert_eq!(
            (v["from"].as_str(), v["mail_date"].as_str(), v["evidence"].as_str()),
            (Some(from), Some(day), Some(quote))
        );
        assert_eq!(v["changes"]["due"]["from"], "2026-09-01", "the change's own `from` is untouched");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// T15.0: a card without the mail fields serializes byte for byte as it did before them: the
    /// three keys are omitted, never `null`, so `surface_oracle.rs`'s references stay frozen.
    #[test]
    fn a_card_without_mail_fields_serializes_exactly_as_before() {
        let dir = std::env::temp_dir().join(format!("qo-approvals-nomail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("approvals")).unwrap();
        let note = "---\ntype: approval\nkind: task\ntitle: \"Something\"\nstatus: pending\nsource_uid: \"gmail:xyz\"\nproposed_at: 2026-08-27\nfirst_proposed_at: 2026-08-27\nexpires: 2026-09-30\nsnooze_until: null\ncreated_by: gmail\n---\n\nBody text.\n";
        crate::pystr::write_text(&dir.join("approvals").join("task-something.md"), note).unwrap();
        let ar = read_approvals(&dir, TODAY);
        let got = crate::ledger::dumps_value(&serde_json::to_value(&ar.cards[0]).unwrap());
        assert_eq!(
            got,
            r#"{"age_days": 1, "changes": null, "expires": "2026-09-30", "first_proposed_at": "2026-08-27", "id": "task-something", "kind": "task", "slug": "task-something", "snooze_until": null, "source_uid": "gmail:xyz", "target": null, "title": "Something", "urgency": null, "why": "Body text."}"#
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Gmail spec D15, email Checkpoint D (minor 4): a card names a sender only when the mail pass
    /// wrote it (`created_by: mail`). A Gmail card, or a hand-made one, that carries a top-level
    /// `from`, `mail_date` or `evidence` (a hand edit, a future writer) shows none of the three: it
    /// serializes exactly as a card without them does.
    #[test]
    fn a_card_not_written_by_the_mail_pass_never_carries_a_sender() {
        let dir = std::env::temp_dir().join(format!("qo-approvals-notmail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("approvals")).unwrap();
        let fields = "from: \"Prof X <x@uni.edu>\"\nmail_date: 2026-08-27\nevidence: \"Lab 5 moved\"\n";
        let gmail = format!("---\ntype: approval\nkind: task\ntitle: \"Something\"\nstatus: pending\nsource_uid: \"gmail:xyz\"\nproposed_at: 2026-08-27\nfirst_proposed_at: 2026-08-27\nexpires: 2026-09-30\nsnooze_until: null\ncreated_by: gmail\n{fields}---\n\nBody text.\n");
        crate::pystr::write_text(&dir.join("approvals").join("task-something.md"), &gmail).unwrap();
        let ar = read_approvals(&dir, TODAY);
        let got = crate::ledger::dumps_value(&serde_json::to_value(&ar.cards[0]).unwrap());
        assert_eq!(
            got,
            r#"{"age_days": 1, "changes": null, "expires": "2026-09-30", "first_proposed_at": "2026-08-27", "id": "task-something", "kind": "task", "slug": "task-something", "snooze_until": null, "source_uid": "gmail:xyz", "target": null, "title": "Something", "urgency": null, "why": "Body text."}"#,
            "a created_by: gmail card shows no sender"
        );
        let hand = gmail.replace("created_by: gmail\n", "");
        crate::pystr::write_text(&dir.join("approvals").join("task-something.md"), &hand).unwrap();
        let v = serde_json::to_value(&read_approvals(&dir, TODAY).cards[0]).unwrap();
        for key in ["from", "mail_date", "evidence"] {
            assert!(v.get(key).is_none(), "a card with no created_by carries no {key}: {v}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // -----------------------------------------------------------------------------------------
    // Task 8: delta, note_detail, build_state, state_json — one payload, never a write.
    // -----------------------------------------------------------------------------------------

    fn zoned(today: Date) -> jiff::Zoned { today.at(9, 0, 0, 0).to_zoned(jiff::tz::TimeZone::get("America/Chicago").unwrap()).unwrap() }

    #[test]
    fn build_state_has_every_region_the_schema_and_a_stable_revision() {
        let vault = Path::new("tests/fixtures/vault-full");
        let s = build_state(vault, View::Today, TODAY, &zoned(TODAY), None);
        assert_eq!((s.schema, s.view.as_str(), s.today.as_str()), (1, "today", "2026-08-28"));
        assert!(s.list.is_none(), "Today carries must_do and recommended, not a list");
        let again = build_state(vault, View::Today, TODAY, &zoned(TODAY), None);
        assert_eq!(s.revision, again.revision);
        let json = state_json(&s);
        for key in ["\"topline\"", "\"delta\"", "\"verdict\"", "\"meter\"", "\"gauge\"", "\"must_do\"", "\"recommended\"", "\"the_day\"", "\"decisions\"", "\"ahead\"", "\"coming_up\"", "\"good_to_know\"", "\"closed_this_week\"", "\"runs_panel\"", "\"issues_panel\"", "\"nav_counts\"", "\"empty\"", "\"unreadable\""] {
            assert!(json.contains(key), "{key} missing from the payload");
        }
        assert!(json.starts_with("{\"ahead\": "), "dumps_value: sorted keys, Python separators: {}", &json[..40]);
    }

    #[test]
    fn a_horizon_view_carries_its_list_and_the_same_rails() {
        let vault = Path::new("tests/fixtures/vault-full");
        let s = build_state(vault, View::Later, TODAY, &zoned(TODAY), None);
        let list = s.list.expect("list");
        assert_eq!((list.horizon.as_str(), list.count), ("later", 1));
        assert_eq!(s.nav_counts.later.count, 1);
    }

    #[test]
    fn build_state_never_writes() {
        for fixture in ["vault-s1", "vault-s1-migrated", "vault-full"] {
            let vault = Path::new("tests/fixtures").join(fixture);
            let snapshot = |root: &Path| -> BTreeMap<std::path::PathBuf, Vec<u8>> {
                let mut out = BTreeMap::new();
                fn walk(dir: &Path, out: &mut BTreeMap<std::path::PathBuf, Vec<u8>>) { for e in std::fs::read_dir(dir).unwrap().flatten() { let p = e.path(); if p.is_dir() { walk(&p, out); } else { out.insert(p.clone(), std::fs::read(&p).unwrap()); } } }
                walk(root, &mut out); out
            };
            let before = snapshot(&vault);
            for view in [View::Today, View::Overdue, View::Week, View::Later, View::AllActive, View::Decisions, View::GoodToKnow, View::Issues, View::Runs] {
                let _ = build_state(&vault, view, TODAY, &zoned(TODAY), Some("2026-08-27T00:00:00.000Z"));
            }
            // R22's guard: note_detail re-loads the vault and re-scans approvals too, so it needs
            // its own turn under this test — one real id, resolved the way a caller would.
            let l = load(&vault, TODAY);
            if let Some(t) = l.ranked.first() {
                let id = note_id(&l, &t.slug);
                let mut journal = crate::journal::Journal::new(&vault);
                let _ = note_detail(&vault, &id, TODAY, &mut journal);
            }
            // v0.4.3 §7: "Show earlier"'s reader never writes either.
            let _ = closed_tasks(&vault, &zoned(TODAY));
            assert_eq!(before, snapshot(&vault), "{fixture}: build_state wrote to the vault");
        }
    }

    #[test]
    fn delta_falls_back_to_the_last_run_and_describes_records() {
        let vault = Path::new("tests/fixtures/vault-full");
        let mut journal = crate::journal::Journal::new(vault);
        let d = delta(vault, TODAY.at(9, 0, 0, 0), None, &mut journal);
        assert!(matches!(d.since_kind.as_str(), "run" | "none"));
        let d2 = delta(vault, TODAY.at(9, 0, 0, 0), Some("2026-08-01T00:00:00.000Z"), &mut journal);
        assert_eq!(d2.since_kind, "seen");
        assert!(!d2.records.is_empty(), "the fixture journal has records after 2026-08-01");
        assert!(d2.records.iter().all(|r| !r.text.is_empty()));
        assert!(!d2.summary.is_empty());
    }

    /// M2 §7.4, spec test 22: a `set_body` record reads as a sentence, and its digests stay in the
    /// record for the page's own logic but are never part of the text.
    #[test]
    fn a_set_body_record_reads_body_edited() {
        let who = (crate::journal::HUMAN_ACTOR, "dashboard");
        let mut spec = crate::journal::NewRecord::new("set_body", "tasks/stats-hw-4.md", who.0, who.1);
        spec.old = serde_json::json!({"sha256": crate::write::body_sha256(""), "bytes": 0});
        spec.new = serde_json::json!({"sha256": crate::write::body_sha256("Read ch. 4\n"), "bytes": 11});
        let record = crate::journal::make_record(spec).unwrap();
        let d = describe(&record);
        assert_eq!(d.text, format!("tasks/stats-hw-4.md: body edited ({} via {})", who.0, who.1));
        assert_eq!((d.op.as_str(), d.field.as_deref()), ("set_body", None));
        assert_eq!(d.old["bytes"], 0);
        assert_eq!(d.new["sha256"], crate::write::body_sha256("Read ch. 4\n"));
        assert!(!d.text.contains(&crate::write::body_sha256("Read ch. 4\n")), "the page never prints the digests");
        // An Obsidian hand-edit names itself the same way as every other record does.
        let mut external = crate::journal::NewRecord::new("set_body", "tasks/a.md", who.0, "external");
        external.new = serde_json::Value::Null;
        let d = describe(&crate::journal::make_record(external).unwrap());
        assert_eq!(d.text, "tasks/a.md: body edited (an Obsidian edit)");
        // The generic reading is untouched for the ops that have none of their own.
        let other = crate::journal::NewRecord::new("create", "tasks/a.md", who.0, who.1);
        assert!(describe(&crate::journal::make_record(other).unwrap()).text.starts_with("tasks/a.md: create ("));
    }

    /// R21: `seen_at` is caller-supplied (Task 9's `--seen-at`, Task 10's persisted per-device
    /// stamp) and must never crash the page. `JsonlLedger::read` derives its own day bound from
    /// the string it is given (ledger.rs's `first_chars`) and filters records itself, so `delta`
    /// has no business byte-slicing `seen_at` before handing it over.
    #[test]
    fn delta_does_not_panic_on_a_short_seen_at() {
        let vault = Path::new("tests/fixtures/vault-full");
        let mut journal = crate::journal::Journal::new(vault);
        let d = delta(vault, TODAY.at(9, 0, 0, 0), Some("x"), &mut journal);
        assert_eq!(d.since_kind, "seen");
        assert!(d.records.is_empty());
    }

    #[test]
    fn note_detail_shows_frontmatter_body_judgment_and_history() {
        let vault = Path::new("tests/fixtures/vault-full");
        let mut journal = crate::journal::Journal::new(vault);
        let l = full();
        let id = note_id(&l, "ph-106-exam-1-prep");
        let d = note_detail(vault, &id, TODAY, &mut journal).expect("found by id");
        assert_eq!((d.slug.as_str(), d.folder.as_str()), ("ph-106-exam-1-prep", "tasks"));
        assert!(d.frontmatter.get("title").is_some());
        let row = d.row.expect("an active task gets its row");
        assert!(row.amend_badge.is_some(), "R22: the fixture's pending amendment targets this task");
        assert!(note_detail(vault, "task_0000000000", TODAY, &mut journal).is_none());
    }

    // -----------------------------------------------------------------------------------------
    // Task 13: every named empty state (F20) is a real state of the live system, asserted.
    // -----------------------------------------------------------------------------------------

    #[test]
    fn an_empty_vault_names_every_empty_state() {
        let dir = std::env::temp_dir().join(format!("qo-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["tasks", "approvals", "config", "state", "info", "issues"] { std::fs::create_dir_all(dir.join(d)).unwrap(); }
        std::fs::copy("tests/fixtures/vault-s1/config/week_template.yaml", dir.join("config").join("week_template.yaml")).unwrap();
        std::fs::copy("tests/fixtures/vault-s1/config/planning.yaml", dir.join("config").join("planning.yaml")).unwrap();
        let s = build_state(&dir, View::Today, TODAY, &zoned(TODAY), None);
        assert!(!s.empty.active);
        assert_eq!(s.verdict.headline, EMPTY_TEXT.active);
        assert_eq!(s.must_do.empty_text.as_deref(), Some(EMPTY_TEXT.must_do));
        assert_eq!(s.recommended.empty_text.as_deref(), Some(EMPTY_TEXT.recommended));
        assert_eq!(s.decisions.empty_text.as_deref(), Some(EMPTY_TEXT.decisions));
        assert_eq!(s.issues_panel.empty_text.as_deref(), Some(EMPTY_TEXT.issues));
        assert_eq!(s.runs_panel.empty_text.as_deref(), Some(EMPTY_TEXT.runs));
        assert!(s.coming_up.is_empty() && s.good_to_know.is_empty());
        assert_eq!(s.ahead.takeaway, "Nothing due in the next fortnight.");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_day_with_no_free_block_says_so_rather_than_hiding_the_lane() {
        // Sunday in vault-s1's template has no classes; put an all-day-window event on it.
        let mut l = load(Path::new("tests/fixtures/vault-s1"), Date::constant(2026, 8, 30));
        let day = Date::constant(2026, 8, 30);
        let busy = crate::weekcal::CalEvent { title: "Away".into(), start: day.at(8, 0, 0, 0), end: day.at(18, 0, 0, 0), all_day: false };
        l.cal = WeekCalendar::from_file(Path::new("tests/fixtures/vault-s1/config/week_template.yaml"), vec![busy]);
        let d = the_day(&l, day);
        assert_eq!(d.empty_text.as_deref(), Some(EMPTY_TEXT.the_day));
        assert_eq!(d.blocks.iter().filter(|b| b.kind == "busy").count(), 1, "the busy block still renders");
    }

    // -----------------------------------------------------------------------------------------
    // Knowlu plan 1, Task 1: the surface bundle.
    // -----------------------------------------------------------------------------------------

    #[test]
    fn expected_due_is_a_vault_local_stamp_not_utc() {
        // vault-full's config/ingest.yaml says America/Chicago; config/runners.yaml says local
        // 12:00/18:00 — this 24h lookback window (see `due_times`) actually catches BOTH the
        // 08-27 18:00 and 08-28 12:00 occurrences, so find the specific stamp rather than
        // assuming the first "local" row is it.
        let v = fixture_full();
        let now_ts: jiff::Timestamp = "2026-08-28T20:00:00Z".parse().unwrap();
        let p = runs_panel(&v, now_ts);
        let local = p
            .expected
            .iter()
            .find(|e| e.runner == "local" && e.due.starts_with("2026-08-28 12:00"))
            .unwrap_or_else(|| panic!("no local row due 2026-08-28 12:00: {:?}", p.expected));
        assert!(!local.due.ends_with('Z'));
    }

    #[test]
    fn a_missing_runners_config_is_a_warning_not_all_clear() {
        let v = fixture_full();
        std::fs::remove_file(v.join("config/runners.yaml")).unwrap();
        let p = runs_panel(&v, pinned_now().timestamp());
        assert!(p.expected.is_empty());
        assert!(p.warnings.is_empty(), "a missing file is Ok(vec![]) upstream — no warning");
        // `name: 3` alone is well-formed (Python's `str(3)`/Rust's `yaml_str` both coerce it, and
        // an entry with no `times` just contributes zero due dates) — the actually malformed case
        // documented on `load_runners_config` is a runner entry with NO `name` at all.
        std::fs::write(v.join("config/runners.yaml"), "runners:\n  - times: [\"12:00\"]\n").unwrap();
        let p = runs_panel(&v, pinned_now().timestamp());
        assert_eq!(p.warnings.len(), 1, "a malformed entry surfaces as one warning: {:?}", p.warnings);
    }

    #[test]
    fn sums_never_print_negative_zero() {
        let v = fixture_full();
        for f in std::fs::read_dir(v.join("tasks")).unwrap().flatten() { std::fs::remove_file(f.path()).unwrap(); }
        let s = build_state(&v, View::Today, pinned_today(), &pinned_now(), None);
        let json = state_json(&s);
        assert!(!json.contains("-0.0"), "{json}");
    }

    #[test]
    fn must_do_has_no_empty_text_beside_an_unreadable_row() {
        let v = fixture_full();
        for f in std::fs::read_dir(v.join("tasks")).unwrap().flatten() { std::fs::remove_file(f.path()).unwrap(); }
        std::fs::write(v.join("tasks/broken.md"), "---\ntitle: [\n---\n").unwrap();
        let s = build_state(&v, View::Today, pinned_today(), &pinned_now(), None);
        assert_eq!(s.unreadable, vec!["tasks/broken.md".to_string()]);
        assert!(s.must_do.empty_text.is_none(), "unreadable rows are the content; no empty text beside them");
    }

    #[test]
    fn verdict_uses_the_shared_empty_string() {
        let v = fixture_full();
        for f in std::fs::read_dir(v.join("tasks")).unwrap().flatten() { std::fs::remove_file(f.path()).unwrap(); }
        let s = build_state(&v, View::Today, pinned_today(), &pinned_now(), None);
        assert_eq!(s.verdict.headline, EMPTY_TEXT.active);
    }

    #[test]
    fn closed_this_week_is_one_row_per_note_and_bounded_by_now() {
        let v = fixture_full();
        let mut j = crate::journal::Journal::new(&v);
        let ctx = crate::write::WriteContext::new("quinn", "dashboard");
        let id = first_task_id(&v);
        // progress 100 + status done in ONE write → one journal moment → one row.
        crate::write::write_literals(&v, &id, &[("progress".into(), "100".into()), ("status".into(), "done".into())], &ctx, &mut j, &Default::default()).unwrap();
        let now = crate::journal::now_ts(None).parse::<jiff::Timestamp>().unwrap().to_zoned(jiff::tz::TimeZone::UTC).datetime();
        let rows = closed_within(&v, now, 7, &mut j);
        assert_eq!(rows.iter().filter(|r| r.id.as_deref() == Some(id.as_str())).count(), 1);
        let past = now.checked_sub(jiff::Span::new().days(1)).unwrap();
        assert!(closed_within(&v, past, 7, &mut j).iter().all(|r| r.id.as_deref() != Some(id.as_str())), "a record after `now` is not closed yet");
    }

    #[test]
    fn delta_records_are_capped_and_say_so() {
        let v = fixture_full();
        let mut j = crate::journal::Journal::new(&v);
        let ctx = crate::write::WriteContext::new("quinn", "dashboard");
        let id = first_task_id(&v);
        for i in 0..(DELTA_RECORD_CAP + 5) {
            crate::write::write_literals(&v, &id, &[("importance".into(), ((i % 5) + 1).to_string())], &ctx, &mut j, &Default::default()).unwrap();
        }
        let d = delta(&v, pinned_now().datetime(), Some("2000-01-01T00:00:00.000Z"), &mut j);
        assert_eq!(d.records.len(), DELTA_RECORD_CAP);
        assert!(d.truncated);
    }

    #[test]
    fn journal_warnings_reach_the_state() {
        // Only `ledger.rs` names a ledger file directly (`only_this_module_opens_ledger_files`);
        // find the fixture's existing day file rather than spelling its extension here.
        let v = fixture_full();
        let journal_dir = v.join("state").join("journal");
        let day_file = std::fs::read_dir(&journal_dir)
            .unwrap()
            .flatten()
            .find(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .expect("fixture-full has a journal day file")
            .path();
        std::fs::write(&day_file, "not json\r\n").unwrap();
        let s = build_state(&v, View::Today, pinned_today(), &pinned_now(), None);
        assert!(!s.warnings.is_empty(), "the ledger's parse warning must surface");
    }

    #[test]
    fn open_hours_is_clamped_like_spare_hours() {
        let v = fixture_full();
        let s = build_state(&v, View::Today, pinned_today(), &pinned_now(), None);
        assert!(s.the_day.open_hours >= 0.0);
        assert!(s.recommended.spare_hours >= 0.0);
    }

    fn first_task_id(v: &std::path::Path) -> String {
        let s = build_state(v, View::Today, pinned_today(), &pinned_now(), None);
        s.must_do.groups[0].rows[0].id.clone()
    }

    // ---- Grades (spec 2026-09-29-grades-design §8): the strip's read model ----------------

    /// A scratch copy of vault-full with two courses (titled so that title order and slug order
    /// disagree) and their `grades/` notes; never touches `tests/fixtures/`.
    fn grades_vault() -> std::path::PathBuf {
        let dir = fixture_full();
        let put = |rel: &str, text: &str| {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        put("courses/zz-bio.md", "---\nid: crs_0000000001\ntype: course\ntitle: Biology 101\ncode: BIO 101\n---\n");
        put("courses/aa-hist.md", "---\nid: crs_0000000002\ntype: course\ntitle: World History\ncode: HIST 110\n---\n");
        put("courses/mm-art.md", "---\nid: crs_0000000003\ntype: course\ntitle: Art 100\ncode: ART 100\n---\n");
        let note = |name: &str, course: &str, fields: &str| {
            put(&format!("grades/{name}.md"), &format!("---\nid: grade_0000000000\ntype: grade\ncourse: {course}\nsource: blackboard\n{fields}---\n"));
        };
        // Biology: an overall column AND points-so-far items, two pending, one removed.
        note("zz-bio-1", "zz-bio", "title: Overall Grade\nsource_uid: _1_1\nkind: overall\npossible: 100\nscore: 91\nstatus: graded\ncounts: true\n");
        note("zz-bio-2", "zz-bio", "title: Quiz 1\nsource_uid: _2_1\nkind: item\npossible: 10\nscore: 8\nstatus: graded\ncounts: true\ncategory: Quizzes\ndue: 2026-08-20T23:59\n");
        note("zz-bio-3", "zz-bio", "title: Lab 1\nsource_uid: _3_1\nkind: item\npossible: 30\nscore: 21\nstatus: graded\ncounts: true\ndue: 2026-08-10T23:59\n");
        note("zz-bio-4", "zz-bio", "title: Exam 2\nsource_uid: _4_1\nkind: item\npossible: 100\nstatus: not-submitted\ncounts: true\ndue: 2026-09-15T23:59\n");
        note("zz-bio-5", "zz-bio", "title: Quiz 2\nsource_uid: _5_1\nkind: item\npossible: 10\nstatus: needs-grading\ncounts: true\ndue: 2026-09-01T23:59\n");
        note("zz-bio-6", "zz-bio", "title: Old\nsource_uid: _6_1\nkind: item\npossible: 10\nstatus: removed\ncounts: true\n");
        // History: no overall column, so the ring is points.
        note("aa-hist-1", "aa-hist", "title: Essay\nsource_uid: _7_1\nkind: item\npossible: 50\nscore: 40\nstatus: graded\ncounts: true\n");
        // Art: nothing graded yet.
        note("mm-art-1", "mm-art", "title: Sketch\nsource_uid: _8_1\nkind: item\npossible: 20\nstatus: in-progress\ncounts: true\n");
        put("state/grades.json", "{\"courses\": {\"failed\": 0, \"matched\": 3, \"skipped\": 0}, \"fetched_at\": \"2026-09-29T15:00:00Z\", \"host\": \"bb.example.edu\"}\n");
        dir
    }

    #[test]
    fn the_read_model_carries_grades_in_course_title_order() {
        let vault = grades_vault();
        let s = build_state(&vault, View::Today, TODAY, &zoned(TODAY), None);
        let titles: Vec<&str> = s.grades.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Art 100", "Biology 101", "World History"], "course-title order, not slug order");
        let art = &s.grades[0];
        assert_eq!((art.basis, art.pct, art.letter, art.family.as_deref()), ("none", None, None, None));
        assert_eq!((art.graded, art.items, art.pending), (0, 1, 1));
        assert_eq!(art.fetched_at.as_deref(), Some("2026-09-29T15:00:00Z"));
        let hist = &s.grades[2];
        assert_eq!((hist.course.as_str(), hist.basis, hist.pct), ("aa-hist", "points", Some(80.0)));
        assert_eq!((hist.letter, hist.family.as_deref()), (Some("B\u{2212}"), Some("B")));
    }

    #[test]
    fn an_overall_course_still_carries_its_points_so_far() {
        let vault = grades_vault();
        let s = build_state(&vault, View::Today, TODAY, &zoned(TODAY), None);
        let bio = &s.grades[1];
        assert_eq!((bio.course.as_str(), bio.basis, bio.pct), ("zz-bio", "overall", Some(91.0)));
        assert_eq!((bio.letter, bio.family.as_deref()), (Some("A\u{2212}"), Some("A")));
        assert_eq!((bio.earned, bio.possible), (29.0, 40.0), "points so far beside the overall");
        assert_eq!((bio.graded, bio.items, bio.pending), (2, 4, 2), "the removed and overall notes are not items");
    }

    #[test]
    fn entries_run_graded_first_then_pending_each_by_due() {
        let vault = grades_vault();
        let s = build_state(&vault, View::Today, TODAY, &zoned(TODAY), None);
        let bio = &s.grades[1];
        let order: Vec<(&str, &str)> = bio.entries.iter().map(|e| (e.title.as_str(), e.status.as_str())).collect();
        assert_eq!(order, [("Lab 1", "graded"), ("Quiz 1", "graded"), ("Quiz 2", "needs-grading"), ("Exam 2", "not-submitted")]);
        let quiz = &bio.entries[1];
        assert_eq!((quiz.score, quiz.possible, quiz.pct, quiz.counts), (Some(8.0), Some(10.0), Some(80.0), true));
        assert_eq!((quiz.category.as_deref(), quiz.due.as_deref()), (Some("Quizzes"), Some("2026-08-20T23:59")));
        assert_eq!(bio.entries[3].pct, None);
    }

    #[test]
    fn a_vault_without_grades_serializes_without_the_key_and_grades_join_the_revision() {
        let plain = fixture_full();
        let s = build_state(&plain, View::Today, TODAY, &zoned(TODAY), None);
        assert!(s.grades.is_empty());
        assert!(!state_json(&s).contains("\"grades\""), "no grades key, so the three references stay byte-identical");
        let vault = grades_vault();
        let with = build_state(&vault, View::Today, TODAY, &zoned(TODAY), None);
        let json = state_json(&with);
        assert!(json.contains("\"grades\": [{"), "{json}");
        assert_ne!(s.revision, with.revision, "a grade change repaints");
    }

    #[test]
    fn a_missing_or_corrupt_grades_state_file_only_drops_fetched_at() {
        let vault = grades_vault();
        std::fs::write(vault.join("state/grades.json"), "{not json").unwrap();
        let s = build_state(&vault, View::Today, TODAY, &zoned(TODAY), None);
        assert_eq!(s.grades.len(), 3);
        assert!(s.grades.iter().all(|c| c.fetched_at.is_none()));
        std::fs::remove_file(vault.join("state/grades.json")).unwrap();
        assert_eq!(build_state(&vault, View::Today, TODAY, &zoned(TODAY), None).grades.len(), 3);
    }
}


/// P18 — §6.4's `moved`, computed live by `load` and never written; the `--window` preview.
#[cfg(test)]
mod moved_tests {
    use super::*;
    use crate::journal::Journal;
    use crate::write::{WriteContext, WriteOpts};
    use std::path::PathBuf;

    /// A Thursday.
    const DAY: Date = Date::constant(2026, 9, 24);
    const NOTE: &str = "commitments/planning-day.md";
    const WEEKDAYS_18: &str = "[{days: [mon, tue, wed, thu, fri], start: \"08:00\", end: \"18:00\"}]";
    const WEEKDAYS_20: &str = "[{days: [mon, tue, wed, thu, fri], start: \"08:00\", end: \"20:00\"}]";
    const WEEKDAYS_22: &str = "[{days: [mon, tue, wed, thu, fri], start: \"08:00\", end: \"22:00\"}]";

    fn now() -> jiff::Zoned {
        DAY.at(9, 0, 0, 0).to_zoned(jiff::tz::TimeZone::UTC).unwrap()
    }

    /// A scratch vault: weekdays busy 08:00–17:30 in a flat 08:00–18:00 template (so the day's
    /// only room is what a later window opens), weekends free, three invented tasks due far out.
    fn vault(name: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("qo-p18-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["config", "tasks", "state"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        // Ruling 11: `note` and `edit` write as the student, which a vault accepts only when its
        // `config/actor.yaml` says so (a vault with none is a legacy `quinn` vault).
        crate::journal::create_actor_file(&dir, crate::journal::HUMAN_ACTOR).unwrap();
        let busy = "[['08:00', '17:30']]";
        std::fs::write(
            dir.join("config").join("week_template.yaml"),
            format!("day_start: '08:00'\nday_end: '18:00'\nclasses:\n  mon: {busy}\n  tue: {busy}\n  wed: {busy}\n  thu: {busy}\n  fri: {busy}\n  sat: []\n  sun: []\n"),
        )
        .unwrap();
        for slug in ["essay", "lab", "reading"] {
            std::fs::write(
                dir.join("tasks").join(format!("{slug}.md")),
                format!("---\ntitle: Invented {slug}\ndue: 2026-11-30\neffort_hours: 1.5\nimportance: 3\n---\n"),
            )
            .unwrap();
        }
        dir
    }

    /// The planning-day note, created through `write::create` with `window`.
    fn note(v: &Path, window: &str) {
        std::fs::create_dir_all(v.join("commitments")).unwrap();
        crate::write::create(
            v,
            NOTE,
            &format!("---\ntype: commitment\nkind: planning-day\nstatus: confirmed\nwindow: {window}\n---\n\nInvented.\n"),
            &WriteContext::new("student", "dashboard"),
            &mut Journal::new(v),
            None,
        )
        .unwrap();
    }

    /// The student edits the note's window through the engine's `write`, as the console does.
    fn edit(v: &Path, window: &str) {
        crate::write::write_literals(
            v,
            NOTE,
            &[("window".to_string(), window.to_string())],
            &WriteContext::new("student", "dashboard"),
            &mut Journal::new(v),
            &WriteOpts::default(),
        )
        .unwrap();
    }

    fn plan(v: &Path, date: Date, start: &str, end: &str) {
        std::fs::write(
            v.join("state").join("plan.json"),
            format!("{{\"date\": \"{date}\", \"end\": \"{end}\", \"start\": \"{start}\"}}\n"),
        )
        .unwrap();
    }

    /// Every file under `v`, with its bytes.
    fn snapshot(v: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut out = BTreeMap::new();
        let mut stack = vec![v.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    out.insert(path.clone(), std::fs::read(&path).unwrap());
                }
            }
        }
        out
    }

    #[test]
    fn surface_reports_moved_at_once_after_a_window_edit_without_a_rank() {
        let v = vault("edit");
        note(&v, WEEKDAYS_18);
        plan(&v, DAY, "08:00", "18:00");
        assert_eq!(load(&v, DAY).moved, None, "an unedited window moves nothing");
        edit(&v, WEEKDAYS_22);
        let moved = load(&v, DAY).moved.expect("the edit shows at once, before any rank");
        assert!(moved.to.evening > 0, "{moved:?}");
        assert_eq!((moved.to.morning, moved.to.afternoon, moved.dropped), (0, 0, 0), "{moved:?}");
        assert!(moved.text.ends_with("moved to this evening"), "{}", moved.text);
        let s = build_state(&v, View::Today, DAY, &now(), None);
        assert_eq!(s.moved, Some(moved.clone()));
        assert!(state_json(&s).contains("\"moved\": {"));
        // The line is the today view's; another view carries none.
        assert_eq!(build_state(&v, View::Week, DAY, &now(), None).moved, None);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn the_first_window_is_diffed_against_the_template() {
        let v = vault("first");
        note(&v, WEEKDAYS_22);
        assert!(!v.join("state").join("plan.json").exists());
        let moved = load(&v, DAY).moved.expect("the template's 08:00–18:00 is the baseline");
        assert!(moved.to.evening > 0, "{moved:?}");
        // An unreadable plan file reads the same way.
        std::fs::write(v.join("state").join("plan.json"), "not json\n").unwrap();
        assert_eq!(load(&v, DAY).moved, Some(moved));
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_second_edit_is_reported_against_the_days_first_window() {
        let v = vault("second");
        note(&v, WEEKDAYS_18);
        plan(&v, DAY, "08:00", "18:00");
        edit(&v, WEEKDAYS_22);
        let first = load(&v, DAY).moved.unwrap();
        edit(&v, WEEKDAYS_20);
        let second = load(&v, DAY).moved.expect("still against the morning's 08:00–18:00");
        // Against the first edit (22:00) a 20:00 end could only drop takes; against 18:00 it opens
        // the evening.
        assert!(second.to.evening > 0, "{second:?}");
        assert_eq!(second.dropped, 0, "{second:?}");
        assert!(second.to.evening <= first.to.evening, "{first:?} {second:?}");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn an_undone_edit_reports_nothing() {
        let v = vault("undo");
        note(&v, WEEKDAYS_18);
        plan(&v, DAY, "08:00", "18:00");
        edit(&v, WEEKDAYS_22);
        assert!(load(&v, DAY).moved.is_some());
        edit(&v, WEEKDAYS_18);
        assert_eq!(load(&v, DAY).moved, None);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_plan_json_from_yesterday_reports_nothing_before_the_first_rank() {
        let v = vault("yesterday");
        note(&v, WEEKDAYS_22);
        plan(&v, add_days(DAY, -1), "08:00", "18:00");
        assert_eq!(load(&v, DAY).moved, None);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn no_note_means_no_moved_key_in_the_json() {
        let v = vault("nonote");
        // A plan file alone is no baseline: without the note there is none.
        plan(&v, DAY, "08:00", "12:00");
        assert_eq!(load(&v, DAY).moved, None);
        let s = build_state(&v, View::Today, DAY, &now(), None);
        assert!(!state_json(&s).contains("\"moved\""), "{}", state_json(&s));
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn surface_load_writes_nothing() {
        let v = vault("nowrite");
        note(&v, WEEKDAYS_18);
        edit(&v, WEEKDAYS_22);
        let before = snapshot(&v);
        assert!(load(&v, DAY).moved.is_some());
        let _ = build_state(&v, View::Today, DAY, &now(), None);
        let _ = build_state_preview(&v, View::Today, DAY, &now(), None, WEEKDAYS_20).unwrap();
        assert_eq!(snapshot(&v), before, "surface must not write, preview included");
        assert!(!v.join("state").join("plan.json").exists());
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn window_preview_diffs_against_the_current_window_and_writes_nothing() {
        let v = vault("preview");
        note(&v, WEEKDAYS_18);
        plan(&v, DAY, "08:00", "18:00");
        edit(&v, WEEKDAYS_22);
        let before = snapshot(&v);
        // Against the current 22:00 window (not the day's 18:00 baseline), 20:00 only drops.
        let s = build_state_preview(&v, View::Today, DAY, &now(), None, WEEKDAYS_20).unwrap();
        let moved = s.moved.clone().expect("20:00 fits less than 22:00");
        assert!(moved.dropped > 0, "{moved:?}");
        assert_eq!(moved.to, crate::commitments::MovedTo::default(), "{moved:?}");
        // The day itself is computed under the proposed window.
        assert_eq!(s.the_day, the_day(&load_with(&v, DAY, Some(&crate::commitments::parse_window(WEEKDAYS_20).unwrap())), DAY));
        // Proposing the current window moves nothing, whatever the baseline says.
        let same = build_state_preview(&v, View::Today, DAY, &now(), None, WEEKDAYS_22).unwrap();
        assert_eq!(same.moved, None);
        // With no note at all the current window is the template, and a preview still works.
        let bare = vault("preview-bare");
        let opened = build_state_preview(&bare, View::Today, DAY, &now(), None, WEEKDAYS_22).unwrap();
        assert!(opened.moved.unwrap().to.evening > 0);
        assert_eq!(snapshot(&v), before);
        let _ = std::fs::remove_dir_all(&v);
        let _ = std::fs::remove_dir_all(&bare);
    }

    #[test]
    fn a_bad_window_argument_is_refused() {
        let v = vault("bad");
        for bad in [
            "[{days: [mon], start: \"22:00\", end: \"08:00\"}]",
            "[{days: [mon], start: \"08:00\", end: \"25:00\"}]",
            "[{days: [someday], start: \"08:00\", end: \"18:00\"}]",
            "not a window",
            "[{days: [mon",
        ] {
            let err = build_state_preview(&v, View::Today, DAY, &now(), None, bad).err();
            assert!(err.is_some(), "{bad} must be refused");
        }
        assert!(build_state_preview(&v, View::Week, DAY, &now(), None, WEEKDAYS_22).is_err());
        let _ = std::fs::remove_dir_all(&v);
    }
}

/// T4b — the all-day lane and "Accepted": an accepted event reads from `archive/` cards and
/// `commitments/` only (the carry's ledger lines are T4c's), and `surface` still writes nothing.
#[cfg(test)]
mod accepted_tests {
    use super::tests::{fixture_full, TODAY};
    use super::*;
    use crate::events::DiscoveredEvent;
    use std::path::PathBuf;

    fn at(day: i8, hour: i8, minute: i8) -> DateTime {
        Date::constant(2026, 8, day).at(hour, minute, 0, 0)
    }

    fn event(uid: &str, start: DateTime, end: DateTime) -> DiscoveredEvent {
        DiscoveredEvent::new(uid, &format!("Event {uid}"), start, end, "campus")
    }

    /// An archived `event-accept` or `event-check` card in the emitter's shape, `instances:` listing
    /// `listed`. `status` is `executed` for an Accept.
    fn card(vault: &Path, name: &str, kind: &str, status: &str, listed: &[&DiscoveredEvent]) {
        use crate::yamlemit::Node;
        let pairs = vec![
            ("id", Node::text("appr_0123456789")),
            ("type", Node::text("approval")),
            ("kind", Node::text(kind)),
            ("title", Node::text("Required · an event")),
            ("status", Node::text(status)),
            ("source_uid", Node::text(&listed[0].uid)),
            ("series_uid", Node::text(&listed[0].series_uid)),
            ("events", Node::Seq(listed.iter().map(|e| Node::text(&e.uid)).collect())),
            (
                "instances",
                Node::Seq(listed.iter().map(|e| crate::eventaccept::Instance::from_event(e).to_node()).collect()),
            ),
            ("created_by", Node::text("events")),
        ];
        let text = format!("---\n{}---\n\nbody\n", crate::yamlemit::safe_dump_block(&Node::map(pairs)));
        std::fs::create_dir_all(vault.join("archive")).unwrap();
        crate::pystr::write_text(&vault.join("archive").join(name), &text).unwrap();
    }

    fn lane_on(vault: &Path, day: Date) -> Vec<String> {
        the_day(&load(vault, day), day).all_day
    }

    #[test]
    fn an_accepted_two_day_event_is_in_the_all_day_lane_on_each_day() {
        let v = fixture_full();
        let day = |n: i8| Date::constant(2026, 8, n);
        let open = |n: i8| the_day(&load(&v, day(n)), day(n)).open_hours;
        let before: Vec<f64> = (27..=31).map(open).collect();
        // Fri 28 00:00 to Sun 30 00:00: Fri and Sat, both inclusive. A zero-length event on Mon 31.
        let two_day = event("lx:1:1", at(28, 0, 0), at(30, 0, 0));
        let zero = event("lx:2:1", at(31, 10, 0), at(31, 10, 0));
        card(&v, "event-two-day.md", "event-accept", "executed", &[&two_day]);
        card(&v, "event-zero.md", "event-check", "executed", &[&zero]);
        let after: Vec<f64> = (27..=31).map(open).collect();
        assert_eq!(before, after, "the lane never moves capacity");
        assert!(lane_on(&v, day(27)).is_empty(), "the day before lists nothing");
        assert_eq!(lane_on(&v, day(28)), ["Event lx:1:1"]);
        assert_eq!(lane_on(&v, day(29)), ["Event lx:1:1"]);
        assert!(lane_on(&v, day(30)).is_empty(), "the day after lists nothing");
        assert_eq!(lane_on(&v, day(31)), ["Event lx:2:1"], "a zero-length event is on its own day");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn the_lane_is_ordered_by_first_day_title_and_uid() {
        let v = fixture_full();
        let mut b = event("lx:b:1", at(28, 0, 0), at(29, 0, 0));
        b.title = "Same".into();
        let mut a = event("lx:a:1", at(28, 0, 0), at(29, 0, 0));
        a.title = "Same".into();
        let mut early = event("lx:c:1", at(27, 0, 0), at(29, 0, 0));
        early.title = "Zed".into();
        card(&v, "event-1.md", "event-accept", "executed", &[&b, &a]);
        card(&v, "event-2.md", "event-accept", "executed", &[&early]);
        let l = load(&v, TODAY);
        let order: Vec<String> = l.accepted.lane.iter().map(|i| i.uid.clone()).collect();
        assert_eq!(order, ["lx:c:1", "lx:a:1", "lx:b:1"]);
        assert_eq!(the_day(&l, TODAY).all_day, ["Zed", "Same", "Same"]);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn an_unanswered_or_declined_card_adds_nothing_to_the_lane() {
        let v = fixture_full();
        let e = event("lx:1:1", at(28, 0, 0), at(29, 0, 0));
        card(&v, "event-a.md", "event-accept", "rejected", &[&e]);
        card(&v, "event-b.md", "event-accept", "expired", &[&e]);
        card(&v, "event-c.md", "event-accept", "pending", &[&e]);
        assert!(lane_on(&v, TODAY).is_empty());
        assert!(accepted_events(&v, &BTreeMap::new()).uids.is_empty());
        let _ = std::fs::remove_dir_all(&v);
    }

    /// A vault holding only a roster and its verdict ledger, as `rank` leaves them.
    fn coming_up_vault(events: &[(DiscoveredEvent, &str)]) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("qo-t4b-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("state")).unwrap();
        for (e, verdict) in events {
            crate::eventledger::record_verdict(&dir, &e.uid, &e.title, TODAY, verdict, "", "", "").unwrap();
        }
        let list: Vec<DiscoveredEvent> = events.iter().map(|(e, _)| e.clone()).collect();
        let ledger = crate::eventledger::load_ledger(&dir, None);
        let path = dir.join("state").join("events.md");
        crate::eventroster::write_roster(&path, &list, &ledger, &Default::default(), TODAY, &[]).unwrap();
        dir
    }

    fn sep(day: i8, from: (i8, i8), to: (i8, i8)) -> (DateTime, DateTime) {
        let d = Date::constant(2026, 9, day);
        (d.at(from.0, from.1, 0, 0), d.at(to.0, to.1, 0, 0))
    }

    #[test]
    fn an_accepted_event_is_marked_in_coming_up() {
        let (s, e) = sep(2, (16, 0), (17, 0));
        let timed = event("lx:t:1", s, e);
        let allday = event("lx:d:1", Date::constant(2026, 9, 3).at(0, 0, 0, 0), Date::constant(2026, 9, 4).at(0, 0, 0, 0));
        let (s, e) = sep(4, (10, 0), (11, 0));
        let booked_hard = event("lx:h:1", s, e);
        let (s, e) = sep(5, (10, 0), (11, 0));
        let booked_check = event("lx:k:1", s, e);
        let (s, e) = sep(6, (10, 0), (11, 0));
        let open = event("lx:u:1", s, e);
        let v = coming_up_vault(&[
            (timed.clone(), "obligation"),
            (allday.clone(), "obligation"),
            (booked_hard.clone(), "obligation"),
            (booked_check.clone(), "opportunity"),
            (open, "obligation"),
        ]);
        card(&v, "event-timed.md", "event-accept", "executed", &[&timed]);
        card(&v, "event-allday.md", "event-check", "executed", &[&allday]);
        // The carry's booking of a later instance of a series: a `kind: event` commitment, no card.
        std::fs::create_dir_all(v.join("commitments")).unwrap();
        for (id, uid) in [("cmt_hhhhhhhhhh", &booked_hard.uid), ("cmt_kkkkkkkkkk", &booked_check.uid)] {
            std::fs::write(
                v.join("commitments").join(format!("{id}.md")),
                format!(
                    "---\nid: {id}\ntype: commitment\nkind: event\nlevel: hard\ntitle: \"An event\"\n\
                     meets: [{{days: [fri], start: \"10:00\", end: \"11:00\"}}]\n\
                     source_uid: \"{uid}\"\nstatus: confirmed\n---\n\nbody\n"
                ),
            )
            .unwrap();
        }
        let rows = coming_up(&v, TODAY, TODAY.at(9, 0, 0, 0));
        let marks: Vec<(&str, bool)> = rows.iter().map(|r| (r.uid.as_str(), r.accepted)).collect();
        assert_eq!(marks, [("lx:t:1", true), ("lx:d:1", true), ("lx:h:1", true), ("lx:k:1", true), ("lx:u:1", false)]);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn accepted_is_absent_from_the_json_when_false() {
        let row = ComingUp {
            uid: "lx:1".into(),
            title: "T".into(),
            start: "2026-09-02T16:00".into(),
            when: "Wed 9/2 16:00".into(),
            location: String::new(),
            organizer: String::new(),
            accepted: false,
            provenance: None,
        };
        let json = serde_json::to_string(&row).unwrap();
        assert!(!json.contains("accepted"), "{json}");
        let json = serde_json::to_string(&ComingUp { accepted: true, ..row }).unwrap();
        assert!(json.contains("\"accepted\":true"), "{json}");
    }
}

/// T4c — PQ3 and P17: a carried date is drawn in the all-day lane from its carry line and carries
/// its provenance in "Coming up"; a `declined` line takes any lane date out; `surface` writes nothing.
#[cfg(test)]
mod carried_tests {
    use super::tests::{fixture_full, TODAY};
    use super::*;
    use crate::events::DiscoveredEvent;
    use crate::eventledger::{record_answer, record_carried_answer, record_declined, record_verdict};

    const CARD: &str = "appr_aaaaaaaaaa";
    const OTHER: &str = "appr_bbbbbbbbbb";

    fn aug(day: i8, hour: i8, minute: i8) -> DateTime {
        Date::constant(2026, 8, day).at(hour, minute, 0, 0)
    }

    fn sep(day: i8, hour: i8, minute: i8) -> DateTime {
        Date::constant(2026, 9, day).at(hour, minute, 0, 0)
    }

    fn event(uid: &str, start: DateTime, end: DateTime) -> DiscoveredEvent {
        DiscoveredEvent::new(uid, &format!("Event {uid}"), start, end, "campus")
    }

    /// An archived executed card, in the emitter's shape, with this id and `executed_at`.
    fn archived(vault: &Path, name: &str, id: &str, executed_at: &str, listed: &[&DiscoveredEvent]) {
        use crate::yamlemit::Node;
        let pairs = vec![
            ("id", Node::text(id)),
            ("type", Node::text("approval")),
            ("kind", Node::text("event-accept")),
            ("title", Node::text("Required · an event")),
            ("status", Node::text("executed")),
            ("executed_at", Node::text(executed_at)),
            ("events", Node::Seq(listed.iter().map(|e| Node::text(&e.uid)).collect())),
            (
                "instances",
                Node::Seq(listed.iter().map(|e| crate::eventaccept::Instance::from_event(e).to_node()).collect()),
            ),
            ("created_by", Node::text("events")),
        ];
        let text = format!("---\n{}---\n\nbody\n", crate::yamlemit::safe_dump_block(&Node::map(pairs)));
        std::fs::create_dir_all(vault.join("archive")).unwrap();
        crate::pystr::write_text(&vault.join("archive").join(name), &text).unwrap();
    }

    /// The carry's line for `e` as the feed gave it, from `from`.
    fn carry(vault: &Path, e: &DiscoveredEvent, verdict: &str, from: &str) {
        record_carried_answer(vault, &e.uid, &e.title, TODAY, verdict, from, e.start(), e.end()).unwrap();
    }

    fn ledger(vault: &Path) -> BTreeMap<String, crate::eventledger::LedgerEntry> {
        crate::eventledger::load_ledger(vault, None)
    }

    /// The roster `rank` writes: `events` and the vault's ledger as it stands.
    fn roster(vault: &Path, events: &[&DiscoveredEvent]) {
        let list: Vec<DiscoveredEvent> = events.iter().map(|e| (*e).clone()).collect();
        let path = vault.join("state").join("events.md");
        crate::eventroster::write_roster(&path, &list, &ledger(vault), &Default::default(), TODAY, &[]).unwrap();
    }

    fn lane(vault: &Path, day: Date) -> (Vec<String>, Vec<Option<String>>) {
        let d = the_day(&load(vault, day), day);
        (d.all_day, d.all_day_uids)
    }

    fn titles(uids: &[&str]) -> Vec<String> {
        uids.iter().map(|u| format!("Event {u}")).collect()
    }

    fn some(uids: &[&str]) -> Vec<Option<String>> {
        uids.iter().map(|u| Some(u.to_string())).collect()
    }

    fn rows(vault: &Path) -> Vec<ComingUp> {
        coming_up(vault, TODAY, TODAY.at(9, 0, 0, 0))
    }

    fn row<'a>(rows: &'a [ComingUp], uid: &str) -> Option<&'a ComingUp> {
        rows.iter().find(|r| r.uid == uid)
    }

    fn lane_uids(vault: &Path) -> Vec<String> {
        accepted_events(vault, &ledger(vault)).lane.into_iter().map(|i| i.uid).collect()
    }

    #[test]
    fn a_carried_lane_date_is_drawn_on_each_day_it_covers() {
        let v = fixture_full();
        let open = |n: i8| the_day(&load(&v, Date::constant(2026, 8, n)), Date::constant(2026, 8, n)).open_hours;
        let before: Vec<f64> = (27..=31).map(open).collect();
        let two_day = event("lx:a:1", aug(28, 0, 0), aug(30, 0, 0));
        let zero = event("lx:b:1", aug(31, 10, 0), aug(31, 10, 0));
        let weekend = event("lx:c:1", aug(28, 17, 0), aug(30, 14, 0));
        let timed = event("lx:d:1", aug(27, 10, 0), aug(27, 11, 0));
        for e in [&two_day, &zero, &weekend, &timed] {
            carry(&v, e, "obligation", CARD);
        }
        let after: Vec<f64> = (27..=31).map(open).collect();
        assert_eq!(before, after, "the lane never moves capacity");
        let on = |n: i8| lane(&v, Date::constant(2026, 8, n)).0;
        assert!(on(27).is_empty(), "a carried timed one-day date is not in the lane, nor is the day before");
        assert_eq!(on(28), titles(&["lx:a:1", "lx:c:1"]));
        assert_eq!(on(29), titles(&["lx:a:1", "lx:c:1"]));
        assert_eq!(on(30), titles(&["lx:c:1"]), "the Fri 5pm to Sun 2pm date covers Sunday; the two-day date does not");
        assert_eq!(on(31), titles(&["lx:b:1"]), "a zero-length date is on its own day");
        assert!(on(30).iter().all(|t| t != "Event lx:a:1"), "the day after the two-day date lists nothing of it");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn the_lane_holds_whatever_the_roster_says() {
        let v = fixture_full();
        let two_day = event("lx:a:1", aug(28, 0, 0), aug(30, 0, 0));
        let zero = event("lx:b:1", aug(31, 10, 0), aug(31, 10, 0));
        let weekend = event("lx:c:1", aug(28, 17, 0), aug(30, 14, 0));
        for e in [&two_day, &zero, &weekend] {
            carry(&v, e, "obligation", CARD);
        }
        let days = |v: &Path| -> Vec<(Vec<String>, Vec<Option<String>>)> {
            (27..=31).map(|n| lane(v, Date::constant(2026, 8, n))).collect()
        };
        // As a feed-failure run leaves it: each date read back as 00:00-01:00.
        roster(&v, &[&two_day, &zero, &weekend]);
        let with_roster = days(&v);
        let _ = std::fs::remove_file(v.join("state").join("events.md"));
        let without = days(&v);
        assert_eq!(with_roster, without);
        assert_eq!(without[1].0, titles(&["lx:a:1", "lx:c:1"]));
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_carried_date_is_listed_with_its_provenance() {
        let v = fixture_full();
        let other = event("lx:o:1", sep(8, 10, 0), sep(8, 11, 0));
        archived(&v, "event-series.md", CARD, "2026-09-24 10:15", &[&other]);
        let timed = event("lx:t:1", sep(2, 16, 0), sep(2, 17, 0));
        let all_day = event("lx:d:1", sep(3, 0, 0), sep(4, 0, 0));
        carry(&v, &timed, "obligation", CARD);
        carry(&v, &all_day, "opportunity", CARD);
        roster(&v, &[&timed, &all_day]);
        let listed = rows(&v);
        for uid in ["lx:t:1", "lx:d:1"] {
            let r = row(&listed, uid).unwrap_or_else(|| panic!("{uid} is listed"));
            assert!(r.accepted, "{uid}");
            assert_eq!(r.provenance.as_deref(), Some("Accepted · from your answer to the series on Thu 9/24"), "{uid}");
        }
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_provenance_without_its_card_has_no_date() {
        let v = fixture_full();
        let timed = event("lx:t:1", sep(2, 16, 0), sep(2, 17, 0));
        carry(&v, &timed, "obligation", CARD);
        roster(&v, &[&timed]);
        let listed = rows(&v);
        assert_eq!(row(&listed, "lx:t:1").unwrap().provenance.as_deref(), Some("Accepted · from your answer to the series"));
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_declined_or_human_answered_date_is_neither_listed_nor_drawn() {
        let v = fixture_full();
        // A declined series' instances: `declined` lines and no carry line.
        let s1 = event("lx:s:1", aug(28, 0, 0), aug(29, 0, 0));
        let s2 = event("lx:s:2", sep(3, 0, 0), sep(4, 0, 0));
        for e in [&s1, &s2] {
            record_verdict(&v, &e.uid, &e.title, TODAY, "obligation", "", "", "").unwrap();
            record_declined(&v, &e.uid, TODAY).unwrap();
        }
        // A carry line, then a `declined` line.
        let carried_then_declined = event("lx:c:1", aug(28, 0, 0), aug(29, 0, 0));
        carry(&v, &carried_then_declined, "obligation", CARD);
        record_declined(&v, &carried_then_declined.uid, TODAY).unwrap();
        // A carry line, then a human `drop` answer.
        let carried_then_dropped = event("lx:h:1", aug(28, 0, 0), aug(29, 0, 0));
        carry(&v, &carried_then_dropped, "obligation", CARD);
        record_answer(&v, &carried_then_dropped.uid, &carried_then_dropped.title, TODAY, "drop", "quinn", None).unwrap();
        // (P17) A card-listed one-day all-day date, confidently judged and in the roster, then declined.
        let listed = event("lx:k:1", aug(28, 0, 0), aug(29, 0, 0));
        archived(&v, "event-accept.md", CARD, "2026-09-24 10:15", &[&listed]);
        record_verdict(&v, &listed.uid, &listed.title, TODAY, "obligation", "", "", "").unwrap();
        record_declined(&v, &listed.uid, TODAY).unwrap();
        let all = [&s1, &s2, &carried_then_declined, &carried_then_dropped, &listed];
        roster(&v, &all);
        assert!(rows(&v).is_empty(), "{:?}", rows(&v));
        assert!(lane(&v, TODAY).0.is_empty() && lane(&v, TODAY).1.is_empty());
        let accepted = accepted_events(&v, &ledger(&v));
        assert!(accepted.lane.is_empty(), "{:?}", accepted.lane);
        assert!(accepted.uids.is_empty(), "{:?}", accepted.uids);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_confidently_judged_carried_date_keeps_its_listing_and_gains_the_label() {
        let v = fixture_full();
        let judged = event("lx:j:1", sep(2, 16, 0), sep(2, 17, 0));
        record_verdict(&v, &judged.uid, &judged.title, TODAY, "opportunity", "strong", "", "").unwrap();
        carry(&v, &judged, "obligation", CARD);
        let dropped = event("lx:p:1", aug(28, 0, 0), aug(29, 0, 0));
        record_verdict(&v, &dropped.uid, &dropped.title, TODAY, "drop", "strong", "", "").unwrap();
        carry(&v, &dropped, "obligation", CARD);
        roster(&v, &[&judged, &dropped]);
        let listed = rows(&v);
        let r = row(&listed, "lx:j:1").expect("listed");
        assert!(r.accepted);
        assert_eq!(r.provenance.as_deref(), Some("Accepted · from your answer to the series"));
        assert!(row(&listed, "lx:p:1").is_none(), "a machine drop stays out of Coming up");
        assert_eq!(lane(&v, TODAY).0, titles(&["lx:p:1"]), "but the carried date is in the lane");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_dropped_lane_date_is_drawn_with_its_uid_until_removed() {
        let v = fixture_full();
        let carried = event("lx:a:1", aug(28, 0, 0), aug(30, 0, 0));
        let timed = event("lx:t:1", aug(27, 10, 0), aug(27, 11, 0));
        let listed = event("lx:k:1", aug(31, 0, 0), sep(1, 0, 0));
        carry(&v, &carried, "obligation", CARD);
        carry(&v, &timed, "obligation", CARD);
        archived(&v, "event-accept.md", OTHER, "2026-09-24 10:15", &[&listed]);
        // A successful fetch's roster: another event, none of the three.
        let another = event("lx:o:1", sep(2, 10, 0), sep(2, 11, 0));
        record_verdict(&v, &another.uid, &another.title, TODAY, "obligation", "", "", "").unwrap();
        roster(&v, &[&another]);
        let on = |n: i8| lane(&v, Date::constant(2026, 8, n));
        for n in [28, 29] {
            assert_eq!(on(n), (titles(&["lx:a:1"]), some(&["lx:a:1"])), "Aug {n}");
        }
        assert_eq!(on(31), (titles(&["lx:k:1"]), some(&["lx:k:1"])));
        let listed_uids: Vec<String> = rows(&v).into_iter().map(|r| r.uid).collect();
        assert_eq!(listed_uids, ["lx:o:1"], "Coming up lists none of the three");

        record_declined(&v, "lx:a:1", TODAY).unwrap();
        for n in [28, 29] {
            assert_eq!(on(n), (Vec::new(), Vec::new()), "Aug {n}");
        }
        assert_eq!(on(31).1, some(&["lx:k:1"]), "the card-listed date is still drawn");
        record_declined(&v, "lx:k:1", TODAY).unwrap();
        assert_eq!(on(31), (Vec::new(), Vec::new()));
        let accepted = accepted_events(&v, &ledger(&v));
        assert!(lane_uids(&v).is_empty());
        for uid in ["lx:a:1", "lx:k:1"] {
            assert!(!accepted.uids.contains(uid), "{uid}");
        }
        assert!(accepted.uids.contains("lx:t:1"), "the timed date is untouched");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_moved_lane_date_is_drawn_on_its_new_day_only() {
        let v = fixture_full();
        // A carried date moved Fri-Sat to Sat-Sun: two lines from one card.
        let moved = event("lx:m:1", aug(28, 0, 0), aug(30, 0, 0));
        carry(&v, &moved, "obligation", CARD);
        let moved_again = event("lx:m:1", aug(29, 0, 0), aug(31, 0, 0));
        carry(&v, &moved_again, "obligation", CARD);
        // A card-listed date on Fri, moved to Sat by a carry line from its card.
        let listed = event("lx:k:1", aug(28, 0, 0), aug(29, 0, 0));
        archived(&v, "event-accept.md", CARD, "2026-09-24 10:15", &[&listed]);
        carry(&v, &event("lx:k:1", aug(29, 0, 0), aug(30, 0, 0)), "obligation", CARD);
        // PQ7: Fri all-day, then Sat 10:00-15:00, from one card: booked, not drawn.
        carry(&v, &event("lx:p:1", aug(28, 0, 0), aug(29, 0, 0)), "obligation", CARD);
        carry(&v, &event("lx:p:1", aug(29, 10, 0), aug(29, 15, 0)), "obligation", CARD);
        let both_moved = || {
            assert_eq!(lane(&v, Date::constant(2026, 8, 28)), (Vec::new(), Vec::new()), "Fri");
            assert_eq!(lane(&v, Date::constant(2026, 8, 29)), (titles(&["lx:k:1", "lx:m:1"]), some(&["lx:k:1", "lx:m:1"])), "Sat");
            assert_eq!(lane(&v, Date::constant(2026, 8, 30)), (titles(&["lx:m:1"]), some(&["lx:m:1"])), "Sun");
        };
        both_moved();
        // A carry line from another card moves neither date (T2b.4's first-line rule).
        carry(&v, &event("lx:k:1", aug(31, 0, 0), sep(1, 0, 0)), "obligation", OTHER);
        carry(&v, &event("lx:m:1", aug(31, 0, 0), sep(1, 0, 0)), "obligation", OTHER);
        both_moved();
        assert_eq!(lane(&v, Date::constant(2026, 8, 31)), (Vec::new(), Vec::new()));
        assert_eq!(lane_uids(&v), ["lx:k:1", "lx:m:1"], "the PQ7 date is in no day's lane");
        assert!(accepted_events(&v, &ledger(&v)).uids.contains("lx:p:1"), "but it is still accepted");
        // Coming up: the card-listed date is accepted with no label, the carried one has it.
        roster(&v, &[&moved_again, &event("lx:k:1", aug(29, 0, 0), aug(30, 0, 0))]);
        let listed_rows = rows(&v);
        let k = row(&listed_rows, "lx:k:1").expect("listed");
        assert!(k.accepted && k.provenance.is_none());
        assert_eq!(
            row(&listed_rows, "lx:m:1").unwrap().provenance.as_deref(),
            Some("Accepted · from your answer to the series on Thu 9/24")
        );
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn the_lane_names_each_accepted_date_by_uid() {
        let v = fixture_full();
        carry(&v, &event("lx:a:1", aug(28, 0, 0), aug(30, 0, 0)), "obligation", CARD);
        let listed = event("lx:k:1", aug(28, 0, 0), aug(29, 0, 0));
        archived(&v, "event-accept.md", CARD, "2026-09-24 10:15", &[&listed]);
        let holiday = |title: &str, from: i8| crate::weekcal::CalEvent {
            title: title.into(),
            start: aug(from, 0, 0),
            end: aug(from + 1, 0, 0),
            all_day: true,
        };
        let mut l = load(&v, TODAY);
        l.cal = WeekCalendar::for_vault(&v, vec![holiday("Holiday", 28), holiday("Quiz day", 27)]);
        let day = |n: i8| the_day(&l, Date::constant(2026, 8, n));
        let fri = day(28);
        assert_eq!(fri.all_day, ["Holiday", "Event lx:a:1", "Event lx:k:1"]);
        assert_eq!(fri.all_day_uids, [None, Some("lx:a:1".to_string()), Some("lx:k:1".to_string())]);
        assert_eq!(fri.all_day_uids.len(), fri.all_day.len());
        let sat = day(29);
        assert_eq!(sat.all_day, ["Event lx:a:1"]);
        assert_eq!(sat.all_day_uids, some(&["lx:a:1"]));
        let thu = day(27);
        assert_eq!(thu.all_day, ["Quiz day"]);
        assert!(thu.all_day_uids.is_empty(), "only calendar entries: no uids");
        let mon = day(31);
        assert!(mon.all_day.is_empty() && mon.all_day_uids.is_empty());
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn provenance_is_absent_from_the_json_when_none() {
        let row = ComingUp {
            uid: "lx:1".into(),
            title: "T".into(),
            start: "2026-09-02T16:00".into(),
            when: "Wed 9/2 16:00".into(),
            location: String::new(),
            organizer: String::new(),
            accepted: false,
            provenance: None,
        };
        let json = serde_json::to_string(&row).unwrap();
        assert!(!json.contains("provenance") && !json.contains("accepted"), "{json}");
        let labelled = ComingUp { accepted: true, provenance: Some("Accepted · from your answer to the series".into()), ..row };
        assert!(serde_json::to_string(&labelled).unwrap().contains("\"provenance\":\"Accepted"));
        let v = fixture_full();
        let plain = serde_json::to_string(&the_day(&load(&v, TODAY), TODAY)).unwrap();
        assert!(!plain.contains("all_day_uids"), "{plain}");
        carry(&v, &event("lx:a:1", aug(28, 0, 0), aug(29, 0, 0)), "obligation", CARD);
        let drawn = serde_json::to_string(&the_day(&load(&v, TODAY), TODAY)).unwrap();
        assert!(drawn.contains("\"all_day_uids\":[\"lx:a:1\"]"), "{drawn}");
        let _ = std::fs::remove_dir_all(&v);
    }

    fn snapshot(dir: &Path, out: &mut BTreeMap<std::path::PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                snapshot(&path, out);
            } else {
                out.insert(path.clone(), std::fs::read(&path).unwrap());
            }
        }
    }

    #[test]
    fn surface_writes_nothing_and_reads_the_same_twice() {
        let v = fixture_full();
        let later = event("lx:b:1", aug(28, 0, 0), aug(29, 0, 0));
        let earlier = event("lx:a:1", aug(28, 0, 0), aug(29, 0, 0));
        let timed = event("lx:t:1", sep(2, 16, 0), sep(2, 17, 0));
        for e in [&later, &earlier, &timed] {
            carry(&v, e, "obligation", CARD);
        }
        archived(&v, "event-accept.md", CARD, "2026-09-24 10:15", &[&event("lx:k:1", aug(28, 0, 0), aug(29, 0, 0))]);
        roster(&v, &[&timed]);
        let mut before = BTreeMap::new();
        snapshot(&v, &mut before);
        let read = || {
            let l = load(&v, TODAY);
            (the_day(&l, TODAY), rows(&v))
        };
        let (first, second) = (read(), read());
        assert_eq!(first, second);
        assert_eq!(first.0.all_day, titles(&["lx:a:1", "lx:b:1", "lx:k:1"]), "(first day, title, uid) order");
        assert_eq!(first.0.all_day_uids, some(&["lx:a:1", "lx:b:1", "lx:k:1"]));
        let mut after = BTreeMap::new();
        snapshot(&v, &mut after);
        assert!(before == after, "surface wrote into the vault");
        let _ = std::fs::remove_dir_all(&v);
    }
}

/// The evening step on the page (evening plan T1c, S1-S3 and S5). Scratch copies are in the temp
/// directory; the fixtures are only ever read in place, by `load_at` and `build_state`, which
/// never write.
#[cfg(test)]
mod evening_tests {
    use super::tests::{pinned_today, TODAY};
    use super::*;
    use std::path::PathBuf;

    fn copy_tree(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).unwrap();
        for entry in std::fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let target = dst.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), &target).unwrap();
            }
        }
    }

    /// A private copy of `vault-s1` (process id plus the test's own name, so parallel tests never
    /// share one).
    fn scratch_s1(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("knowlu-evening-surface-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        copy_tree(Path::new("tests/fixtures/vault-s1"), &dir);
        dir
    }

    /// One active task note: `id`, slug (the file name), effort and due, written to the COPY only.
    fn put_task(vault: &Path, slug: &str, id: &str, hours: f64, due: &str) {
        let text = format!(
            "---\nid: {id}\ntitle: \"{slug}\"\ncourse: cs-100\ndomain: school\ndue: {due}\n\
             effort_hours: {hours:?}\neffort_confidence: low\neffort_source: inferred\nimportance: 2\n\
             status: active\nprogress: 0\ncreated_by: claude\n---\n\nBody text.\n"
        );
        std::fs::write(vault.join("tasks").join(format!("{slug}.md")), text).unwrap();
    }

    fn at(hour: i8, minute: i8) -> DateTime {
        TODAY.at(hour, minute, 0, 0)
    }

    /// The civil moment `m` in the vault's zone, as `surface` hands it to `build_state`.
    fn zoned_at(m: DateTime) -> jiff::Zoned {
        m.to_zoned(jiff::tz::TimeZone::get("America/Chicago").unwrap()).unwrap()
    }

    fn slugs(l: &Loaded) -> Vec<String> {
        l.ranked.iter().map(|t| t.slug.clone()).collect()
    }

    #[test]
    fn build_state_after_the_hour_leads_must_do_with_due_today() {
        let vault = scratch_s1("s2");
        put_task(&vault, "evening-probe", "task_e5e0000001", 1.0, "2026-08-28T23:59");
        let label = |m: DateTime| {
            let s = build_state(&vault, View::Today, TODAY, &zoned_at(m), None);
            s.must_do.groups.first().map(|g| g.label.clone())
        };
        assert_eq!(label(at(9, 0)).as_deref(), Some("Overdue"), "by day, the overdue homework leads");
        assert_eq!(label(at(21, 0)).as_deref(), Some("Overdue"), "at 21:00 the short overdue reflection fits ahead of tonight's task");
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// No fixture task is due on 2026-08-28, so the moment cannot move any fixture's ranking.
    #[test]
    fn the_fixture_vaults_rank_the_same_at_nine_and_nine_pm() {
        for fixture in ["vault-s1", "vault-s1-migrated", "vault-full"] {
            let vault = PathBuf::from("tests/fixtures").join(fixture);
            let evening = slugs(&load_at(&vault, pinned_today(), None, Some(at(21, 0))));
            let plain = slugs(&load(&vault, pinned_today()));
            assert!(!plain.is_empty(), "{fixture} ranks something");
            assert_eq!(evening, plain, "{fixture}: the evening moment changed a fixture's order");
        }
    }

    /// The meter's spill swaps after the hour on purpose (spec section 1): the overdue lab fits
    /// by day and the evening task spills; at night the task fits and the lab spills.
    #[test]
    fn the_meter_spills_the_overdue_lab_after_the_hour() {
        let vault = scratch_s1("s5");
        for entry in std::fs::read_dir(vault.join("tasks")).unwrap() {
            std::fs::remove_file(entry.unwrap().path()).unwrap();
        }
        put_task(&vault, "overdue-lab", "task_1ab0000001", 3.0, "2026-08-26T23:59");
        put_task(&vault, "evening-probe", "task_e5e0000001", 1.0, "2026-08-28T23:59");
        // Exactly 3.0h of capacity on Friday 2026-08-28: 08:00-11:00, no classes.
        std::fs::write(
            vault.join("config").join("week_template.yaml"),
            "day_start: \"08:00\"\nday_end: \"11:00\"\nmin_block_minutes: 45\nclasses:\n  mon: []\n  tue: []\n  \
             wed: []\n  thu: []\n  fri: []\n  sat: []\n  sun: []\n",
        )
        .unwrap();
        let meter_at = |m: DateTime| build_state(&vault, View::Today, TODAY, &zoned_at(m), None).meter;
        let ids = |m: &Meter| m.spill_items.iter().map(|i| i.id.clone()).collect::<Vec<_>>();
        let (day, night) = (meter_at(at(9, 0)), meter_at(at(21, 0)));
        assert_eq!(ids(&day), ["task_e5e0000001"], "9am: the lab fits, the task spills");
        assert_eq!(ids(&night), ["task_1ab0000001"], "9pm: the task fits, the lab spills");
        assert_eq!((day.spill_hours, night.spill_hours), (1.0, 1.0));
        assert_eq!(day.spill_blocks, night.spill_blocks);
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// The `must_do` groups at `m` as (label, row slugs) pairs, in page order.
    fn groups_at(vault: &Path, m: DateTime) -> Vec<(String, Vec<String>)> {
        let s = build_state(vault, View::Today, TODAY, &zoned_at(m), None);
        s.must_do
            .groups
            .iter()
            .map(|g| (g.label.clone(), g.rows.iter().map(|r| r.slug.clone()).collect()))
            .collect()
    }

    fn pair(label: &str, slugs: &[&str]) -> (String, Vec<String>) {
        (label.to_string(), slugs.iter().map(|s| s.to_string()).collect())
    }

    /// DS1 (deadline-ordering T1e): a group is a consecutive run of one label in rank order, so a
    /// label may recur when another sits between its rows.
    #[test]
    fn must_do_groups_are_consecutive_runs_in_rank_order() {
        let vault = scratch_s1("ds1");
        put_task(&vault, "ds-probe", "task_d50000001", 1.0, "2026-08-28T23:59");
        assert_eq!(
            groups_at(&vault, at(21, 0)),
            [
                pair("Overdue", &["task-erste-reflexion"]),
                pair("Due today", &["ds-probe"]),
                pair("Overdue", &["cs-100-hw-01"]),
            ],
            "at 21:00 the short reflection, then tonight's probe, then the homework"
        );
        assert_eq!(
            groups_at(&vault, at(9, 0)),
            [
                pair("Overdue", &["cs-100-hw-01", "task-erste-reflexion"]),
                pair("Due today", &["ds-probe"]),
            ],
            "at 09:00 the overdue pair, then the probe"
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS2: a due time that has passed today reads Overdue, not Due today.
    #[test]
    fn a_due_time_passed_today_reads_overdue() {
        let vault = scratch_s1("ds2");
        put_task(&vault, "ds-probe", "task_d50000002", 1.0, "2026-08-28T10:00");
        let label_of = |m: DateTime| {
            groups_at(&vault, m)
                .into_iter()
                .find(|(_, rows)| rows.iter().any(|s| s == "ds-probe"))
                .map(|(label, _)| label)
        };
        assert_eq!(label_of(at(15, 0)).as_deref(), Some("Overdue"), "10:00 has passed at 15:00");
        assert_eq!(label_of(at(9, 0)).as_deref(), Some("Due today"), "10:00 is ahead at 09:00");
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS3: rows inside one run keep rank order; `sort_rows` (start-by) would invert these two.
    #[test]
    fn rows_inside_a_run_keep_rank_order() {
        let vault = scratch_s1("ds3");
        put_task(&vault, "ds-short", "task_d50000003", 1.0, "2026-08-28T21:30");
        put_task(&vault, "ds-long", "task_d50000004", 4.5, "2026-08-28T23:59");
        let today_rows: Vec<String> = groups_at(&vault, at(18, 0))
            .into_iter()
            .filter(|(label, _)| label == "Due today")
            .flat_map(|(_, rows)| rows)
            .collect();
        assert_eq!(today_rows, ["ds-short", "ds-long"], "rank order, not start-by order");
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS4 (guard): the designation and `moved` read pressure order, so the moment does not change
    /// them.
    #[test]
    fn the_designation_and_moved_read_pressure_order() {
        let vault = scratch_s1("ds4");
        put_task(&vault, "ds-probe", "task_d50000001", 1.0, "2026-08-28T23:59");
        let evening = load_at(&vault, pinned_today(), None, Some(at(21, 0)));
        let plain = load(&vault, pinned_today());
        assert_eq!(format!("{:?}", evening.takes), format!("{:?}", plain.takes), "takes");
        assert_eq!(format!("{:?}", evening.moved), format!("{:?}", plain.moved), "moved");
        let _ = std::fs::remove_dir_all(&vault);
    }

    // ---- Deadline ordering T1f: the meter and its line (DS5, DS12, DS13). ----

    /// A probe note in the COPY: `id`, a title, optional `effort_hours`, its `effort_confidence`,
    /// `due`, `importance`, and any extra frontmatter lines (`rank_override`, `needs_enrichment`).
    fn put_probe(vault: &Path, slug: &str, title: &str, hours: Option<f64>, confidence: &str, due: &str, importance: i64, extra: &str) {
        let effort = hours.map(|h| format!("effort_hours: {h:?}\n")).unwrap_or_default();
        // Note ids are `task_` plus ten hex digits: the slug's first five bytes, in hex.
        let id: String = slug.bytes().take(5).map(|b| format!("{b:02x}")).collect();
        let text = format!(
            "---\nid: task_{id:0<10}\ntitle: \"{title}\"\ncourse: cs-100\ndomain: school\ndue: {due}\n\
             {effort}effort_confidence: {confidence}\neffort_source: inferred\nimportance: {importance}\n\
             {extra}status: active\nprogress: 0\ncreated_by: claude\n---\n\nBody text.\n"
        );
        std::fs::write(vault.join("tasks").join(format!("{slug}.md")), text).unwrap();
    }

    /// `scratch_s1` with the fixture's own tasks removed, so only the probes are Must do work.
    fn probe_vault(name: &str) -> PathBuf {
        let vault = scratch_s1(name);
        for entry in std::fs::read_dir(vault.join("tasks")).unwrap() {
            std::fs::remove_file(entry.unwrap().path()).unwrap();
        }
        vault
    }

    const DUE: &str = "2026-08-28T23:59";

    /// X 1h, Y 2.5h, Z 1.5h, all due `D 23:59`, in that pressure order (setup asserts it).
    fn put_xyz(vault: &Path, x_confidence: &str, x_extra: &str, y_confidence: &str) {
        put_probe(vault, "ds-x", "X", Some(1.0), x_confidence, DUE, 5, x_extra);
        put_probe(vault, "ds-y", "Y", Some(2.5), y_confidence, DUE, 3, "");
        put_probe(vault, "ds-z", "Z", Some(1.5), "low", DUE, 1, "");
        let order = slugs(&load(vault, pinned_today()));
        assert_eq!(order, ["ds-x", "ds-y", "ds-z"], "setup: pressure order");
        let wont: Vec<String> =
            load_at(vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit.iter().map(|w| w.slug.clone()).collect();
        assert_eq!(wont, ["ds-y"], "setup: the walk names Y");
    }

    fn meter_at(vault: &Path, m: DateTime) -> Meter {
        build_state(vault, View::Today, TODAY, &zoned_at(m), None).meter
    }

    /// DS5: a won't-fit item leads `spill_items` with its deadline; the totals are the 09:00 page's.
    #[test]
    fn spill_items_list_wont_fit_first_and_totals_hold() {
        let vault = probe_vault("ds5");
        put_xyz(&vault, "low", "", "low");
        let (night, day) = (meter_at(&vault, at(21, 0)), meter_at(&vault, at(9, 0)));
        let first = night.spill_items.first();
        assert_eq!(first.map(|i| i.title.as_str()), Some("Y"), "the won't-fit item leads the spill");
        assert_eq!(first.and_then(|i| i.deadline.as_deref()), Some("2026-08-28T23:59"));
        assert_eq!(
            (night.fit_blocks, night.spill_blocks, night.capped, night.spill_hours),
            (day.fit_blocks, day.spill_blocks, day.capped, day.spill_hours),
            "the totals' formulas are untouched"
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS12: the meter line names what has to give, and only when something does.
    #[test]
    fn the_meter_line_names_what_has_to_give() {
        let vault = probe_vault("ds12");
        // No W (at 09:00 everything fits): the line is absent.
        put_xyz(&vault, "low", "needs_enrichment: true\n", "low");
        assert_eq!(meter_at(&vault, at(9, 0)).give_text, None, "no W, no line");
        // One item; `needs_enrichment` alone is not a placeholder.
        assert_eq!(
            meter_at(&vault, at(21, 0)).give_text.as_deref(),
            Some("If something has to give: Y (2.5h). Everything else fits by its deadline."),
        );
        // A pinned Must do item: the clause says so.
        put_probe(&vault, "ds-pin", "Lab Pin", Some(0.5), "low", DUE, 2, "rank_override: 1\n");
        assert_eq!(
            meter_at(&vault, at(21, 0)).give_text.as_deref(),
            Some("If something has to give: Y (2.5h). Everything else fits by its deadline, not counting Lab Pin, which you pinned."),
        );
        std::fs::remove_file(vault.join("tasks").join("ds-pin.md")).unwrap();
        // X a placeholder (`effort_confidence: unset`) in Y's prefix: one item has no estimate.
        put_xyz(&vault, "unset", "", "low");
        let one = meter_at(&vault, at(21, 0)).give_text.unwrap_or_default();
        assert!(one.contains("This may not all fit: 1 item has no time estimate yet."), "{one:?}");
        // X and Y both placeholders: two items.
        put_xyz(&vault, "unset", "", "unset");
        let two = meter_at(&vault, at(21, 0)).give_text.unwrap_or_default();
        assert!(two.contains("This may not all fit: 2 items have no time estimate yet."), "{two:?}");
        let _ = std::fs::remove_dir_all(&vault);

        // Two items (DP21's set): B and C, hours summed.
        let vault = probe_vault("ds12b");
        put_probe(&vault, "ds-k", "K", Some(1.0), "low", DUE, 3, "");
        put_probe(&vault, "ds-b", "B", Some(2.0), "low", "2026-08-28T22:30", 3, "");
        put_probe(&vault, "ds-c", "C", Some(2.5), "low", "2026-08-28T23:30", 3, "");
        put_probe(&vault, "ds-d", "D", Some(0.5), "low", "2026-08-26T23:59", 3, "");
        let wont: Vec<String> =
            load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit.iter().map(|w| w.slug.clone()).collect();
        assert_eq!(wont, ["ds-b", "ds-c"], "setup: DP21's walk");
        assert_eq!(
            meter_at(&vault, at(21, 0)).give_text.as_deref(),
            Some("If something has to give: B and C (4.5h)."),
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS12 (T4b review I-1, Quinn's wording): several won't-fit items plus a pinned Must do item
    /// name the pin after the assurance.
    #[test]
    fn the_meter_line_names_a_pin_with_several_items() {
        let vault = probe_vault("ds12c");
        put_probe(&vault, "ds-k", "K", Some(1.0), "low", DUE, 3, "");
        put_probe(&vault, "ds-b", "B", Some(2.0), "low", "2026-08-28T22:30", 3, "");
        put_probe(&vault, "ds-c", "C", Some(2.5), "low", "2026-08-28T23:30", 3, "");
        put_probe(&vault, "ds-d", "D", Some(0.5), "low", "2026-08-26T23:59", 3, "");
        put_probe(&vault, "ds-pin", "Lab Pin", Some(0.5), "low", DUE, 2, "rank_override: 1\n");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-b", "ds-c"], "setup: the pin leaves DP21's walk alone");
        assert_eq!(
            meter_at(&vault, at(21, 0)).give_text.as_deref(),
            Some("If something has to give: B and C (4.5h). Everything else fits by its deadline, not counting Lab Pin, which you pinned."),
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS12 (T4b review I-1): a placeholder in play plus a pin; the pin is named in the same line.
    #[test]
    fn the_meter_line_names_a_pin_with_a_placeholder() {
        let vault = probe_vault("ds12d");
        put_xyz(&vault, "unset", "", "low");
        put_probe(&vault, "ds-pin", "Lab Pin", Some(0.5), "low", DUE, 2, "rank_override: 1\n");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-y"], "setup: the pin leaves the walk alone");
        assert_eq!(
            meter_at(&vault, at(21, 0)).give_text.as_deref(),
            Some("If something has to give: Y (2.5h). This may not all fit: 1 item has no time estimate yet, and Lab Pin, which you pinned, isn't counted."),
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T4b round-2 review: two pins read "aren't counted", not "isn't counted".
    #[test]
    fn the_meter_line_pluralises_two_pins_with_a_placeholder() {
        let vault = probe_vault("ds12e");
        put_xyz(&vault, "unset", "", "low");
        put_probe(&vault, "ds-pin", "Lab Pin", Some(0.5), "low", DUE, 2, "rank_override: 1\n");
        put_probe(&vault, "ds-pin2", "Quiz 4", Some(0.5), "low", DUE, 2, "rank_override: 2\n");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-y"], "setup: the pins leave the walk alone");
        assert_eq!(
            meter_at(&vault, at(21, 0)).give_text.as_deref(),
            Some("If something has to give: Y (2.5h). This may not all fit: 1 item has no time estimate yet, and Lab Pin and Quiz 4, which you pinned, aren't counted."),
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS5 (T4b review I-2): a `due` with no time part gives a date-only spill deadline.
    #[test]
    fn a_bare_date_spill_deadline_has_no_time() {
        let vault = probe_vault("ds5b");
        put_probe(&vault, "ds-x", "X", Some(1.0), "low", "2026-08-28", 5, "");
        put_probe(&vault, "ds-y", "Y", Some(2.5), "low", "2026-08-28", 3, "");
        put_probe(&vault, "ds-z", "Z", Some(1.5), "low", "2026-08-28", 1, "");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-y"], "setup: the walk names Y");
        let first = meter_at(&vault, at(21, 0)).spill_items.into_iter().next();
        assert_eq!(first.as_ref().map(|i| i.title.as_str()), Some("Y"));
        assert_eq!(first.and_then(|i| i.deadline).as_deref(), Some("2026-08-28"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS13 (guard): the `--window` preview ranks at the page's moment, on the previewed calendar.
    #[test]
    fn the_window_preview_ranks_at_the_page_moment() {
        let vault = probe_vault("ds13");
        put_xyz(&vault, "low", "", "low");
        let window = "[{days: [mon, tue, wed, thu, fri], start: \"08:00\", end: \"22:00\"}]";
        let m = at(21, 0);
        let state = build_state_preview(&vault, View::Today, TODAY, &zoned_at(m), None, window).unwrap();
        let rows: Vec<String> =
            state.must_do.groups.iter().flat_map(|g| g.rows.iter().map(|r| r.slug.clone())).collect();
        let previewed = load_at(&vault, TODAY, Some(&crate::commitments::parse_window(window).unwrap()), Some(m));
        let expected: Vec<String> = plan_at(&previewed.tasks, TODAY, &previewed.cal, Some(m))
            .order
            .iter()
            .map(|t| t.slug.clone())
            .filter(|s| rows.contains(s))
            .collect();
        assert_eq!(rows.len(), 3, "the three probes are Must do");
        assert_eq!(rows, expected, "the preview's Must do rows follow plan_at on the previewed calendar");
        let _ = std::fs::remove_dir_all(&vault);
    }

    // ---- Deadline ordering T1g: the row line and placeholders (DS6-DS11, DS14) and two guards. ----

    /// The Must do row for `slug` at `m`, as (`fit_text`, `fit_why`).
    fn fit_of(vault: &Path, m: DateTime, slug: &str) -> (Option<String>, Option<String>) {
        let state = build_state(vault, View::Today, TODAY, &zoned_at(m), None);
        let row = state
            .must_do
            .groups
            .iter()
            .flat_map(|g| g.rows.iter())
            .find(|r| r.slug == slug)
            .unwrap_or_else(|| panic!("no Must do row for {slug}"));
        (row.fit_text.clone(), row.fit_why.clone())
    }

    fn wont_slugs(vault: &Path, m: DateTime) -> Vec<String> {
        load_at(vault, pinned_today(), None, Some(m)).plan.wont_fit.iter().map(|w| w.slug.clone()).collect()
    }

    fn some(s: &str) -> Option<String> {
        Some(s.to_string())
    }

    /// DS6: only a won't-fit row carries the line.
    #[test]
    fn the_row_line_is_only_on_wont_fit_rows() {
        let vault = probe_vault("ds6");
        put_xyz(&vault, "low", "", "low");
        assert_eq!(fit_of(&vault, at(21, 0), "ds-y").0, some("Won't fit before 11:59 pm"));
        assert_eq!(fit_of(&vault, at(21, 0), "ds-x").0, None);
        assert_eq!(fit_of(&vault, at(21, 0), "ds-z").0, None);
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS7: a later day names its weekday. 2026-08-28 is a Friday.
    #[test]
    fn a_later_day_names_its_weekday() {
        let vault = probe_vault("ds7");
        put_probe(&vault, "ds-sat", "Sat", Some(5.0), "low", "2026-08-29T08:30", 3, "");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-sat"], "setup: 3.5h of time for 5h of work");
        assert_eq!(fit_of(&vault, at(21, 0), "ds-sat").0, some("Won't fit before Sat 8:30 am"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS8: a bare date never prints a clock time.
    #[test]
    fn a_bare_date_due_prints_no_clock_time() {
        let vault = probe_vault("ds8");
        put_probe(&vault, "ds-tonight", "Tonight", Some(10.0), "low", "2026-08-28", 3, "");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-tonight"], "setup");
        assert_eq!(fit_of(&vault, at(21, 0), "ds-tonight").0, some("Won't fit by tonight"));
        let _ = std::fs::remove_dir_all(&vault);
        let vault = probe_vault("ds8b");
        put_probe(&vault, "ds-sat", "Sat", Some(40.0), "low", "2026-08-29", 3, "");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-sat"], "setup");
        assert_eq!(fit_of(&vault, at(21, 0), "ds-sat").0, some("Won't fit by Sat"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS9: a placeholder in the prefix makes the verdict "may not fit", whichever item is first.
    /// X is a placeholder by `effort_confidence: unset`, and again by having no `effort_hours` key.
    #[test]
    fn a_placeholder_in_the_prefix_reads_may_not_fit_in_both_orders() {
        let want = some("May not fit before 11:59 pm \u{b7} depends on 1 item with no time estimate yet");
        for (x_importance, y_importance, label) in [(5, 3, "X first"), (3, 5, "Y first")] {
            for (x_hours, x_confidence) in [(Some(1.0), "unset"), (None, "low")] {
                let vault = probe_vault("ds9");
                put_probe(&vault, "ds-x", "X", x_hours, x_confidence, DUE, x_importance, "");
                put_probe(&vault, "ds-y", "Y", Some(2.5), "low", DUE, y_importance, "");
                let order = slugs(&load(&vault, pinned_today()));
                let first = if x_importance > y_importance { "ds-x" } else { "ds-y" };
                assert_eq!(order[0], first, "setup: {label}");
                assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-y"], "setup: {label} names Y");
                assert_eq!(fit_of(&vault, at(21, 0), "ds-y").0, want, "{label}, X {x_hours:?} {x_confidence}");
                let _ = std::fs::remove_dir_all(&vault);
            }
        }
    }

    /// DS10: the named item's own estimate is the placeholder.
    #[test]
    fn a_placeholder_wont_fit_item_reads_no_time_estimate_yet() {
        let vault = probe_vault("ds10");
        put_xyz(&vault, "low", "", "unset");
        assert_eq!(
            fit_of(&vault, at(21, 0), "ds-y").0,
            some("May not fit before 11:59 pm \u{b7} no time estimate yet")
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS11: the explanation comes from the walk's record at removal.
    #[test]
    fn fit_why_comes_from_the_prefix_at_removal() {
        let late = "doing it would leave other work due by 11:59 pm late.";
        // DP21's set: B does not fit alone; C fits alone but is removed when K overflows.
        let vault = probe_vault("ds11");
        put_probe(&vault, "ds-k", "K", Some(1.0), "low", DUE, 3, "");
        put_probe(&vault, "ds-b", "B", Some(2.0), "low", "2026-08-28T22:30", 3, "");
        put_probe(&vault, "ds-c", "C", Some(2.5), "low", "2026-08-28T23:30", 3, "");
        put_probe(&vault, "ds-d", "D", Some(0.5), "low", "2026-08-26T23:59", 3, "");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-b", "ds-c"], "setup: DP21's walk");
        let b = fit_of(&vault, at(21, 0), "ds-b").1;
        let c = fit_of(&vault, at(21, 0), "ds-c").1;
        assert_eq!(b, some("2.0h left; you have 1.5h before it's due."));
        assert_eq!(c, some(&format!("2.5h left; {late}")));
        assert!(!c.unwrap_or_default().contains("you have"), "C fits alone and must not read as fitting");
        let _ = std::fs::remove_dir_all(&vault);
        // Example (d): Y overflowed itself; no count and no "1 other".
        let vault = probe_vault("ds11y");
        put_xyz(&vault, "low", "", "low");
        let y = fit_of(&vault, at(21, 0), "ds-y").1;
        assert_eq!(y, some(&format!("2.5h left; {late}")));
        assert!(!y.unwrap_or_default().contains("1 other"));
        let _ = std::fs::remove_dir_all(&vault);
        // An overflower with a bare-date due prints "tonight", never a clock time.
        let vault = probe_vault("ds11t");
        put_probe(&vault, "ds-k", "K", Some(1.0), "low", "2026-08-28", 3, "");
        put_probe(&vault, "ds-c", "C", Some(2.5), "low", "2026-08-28T23:30", 3, "");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-c"], "setup: K overflows and C goes");
        assert_eq!(
            fit_of(&vault, at(21, 0), "ds-c").1,
            some("2.5h left; doing it would leave other work due by tonight late.")
        );
        let _ = std::fs::remove_dir_all(&vault);
        // ... and a later bare date prints the weekday alone. Saturday has 1139 minutes before its
        // end; nine 2h items due Saturday overflow it, and C (the longest, 150) is removed.
        let vault = probe_vault("ds11s");
        for n in 1..=9 {
            put_probe(&vault, &format!("ds-f{n}"), &format!("F{n}"), Some(2.0), "low", "2026-08-29", 3, "");
        }
        put_probe(&vault, "ds-c", "C", Some(2.5), "low", "2026-08-28T23:30", 3, "");
        let walk = load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit;
        assert_eq!(walk.iter().map(|w| w.slug.as_str()).collect::<Vec<_>>(), ["ds-c"], "setup: the ninth overflows, C goes");
        assert_eq!(walk[0].overflower, "ds-f9", "setup: a bare Saturday date overflowed");
        assert_eq!(
            fit_of(&vault, at(21, 0), "ds-c").1,
            some("2.5h left; doing it would leave other work due by Sat late.")
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// DS14 (guard): `needs_enrichment` alone is not a placeholder.
    #[test]
    fn needs_enrichment_alone_is_not_a_placeholder() {
        let vault = probe_vault("ds14");
        put_xyz(&vault, "medium", "needs_enrichment: true\n", "low");
        assert!(!is_placeholder(&load(&vault, pinned_today()), "ds-x"), "setup");
        assert_eq!(wont_slugs(&vault, at(21, 0)), ["ds-y"], "setup: the walk names Y");
        // Y is the walk's overflower with a real estimate: the plan's exact text, never "May not fit".
        assert_eq!(fit_of(&vault, at(21, 0), "ds-y").0, some("Won't fit before 11:59 pm"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T4a review m-3 (guard): with a planning-day note `moved` is Some, and the moment does not
    /// change it (it reads the pressure order).
    #[test]
    fn moved_reads_the_pressure_order_with_a_planning_day() {
        let vault = scratch_s1("moved");
        put_task(&vault, "ds-probe", "task_d50000001", 1.0, "2026-08-28T23:59");
        std::fs::create_dir_all(vault.join("commitments")).unwrap();
        std::fs::write(
            vault.join("commitments").join("planning-day.md"),
            "---\nid: cmt_00000000b1\ntype: commitment\nkind: planning-day\nstatus: confirmed\n\
             window: [{days: [mon, tue, wed, thu, fri], start: \"08:00\", end: \"22:00\"}]\n---\n\nInvented.\n",
        )
        .unwrap();
        // Friday is busy 08:00-17:30 in the COPY's template, so only the widened evening has room.
        std::fs::write(
            vault.join("config").join("week_template.yaml"),
            "day_start: \"08:00\"\nday_end: \"18:00\"\nmin_block_minutes: 45\nclasses:\n  mon: []\n  tue: []\n  wed: []\n  \
             thu: []\n  fri: [[\"08:00\", \"17:30\"]]\n  sat: []\n  sun: []\n",
        )
        .unwrap();
        // The day's first window was 08:00-18:00; the note has since widened it.
        std::fs::create_dir_all(vault.join("state")).unwrap();
        std::fs::write(
            vault.join("state").join("plan.json"),
            "{\"date\": \"2026-08-28\", \"end\": \"18:00\", \"start\": \"08:00\"}\n",
        )
        .unwrap();
        let plain = load(&vault, pinned_today());
        assert!(plain.moved.is_some(), "setup: a widened window moves work, so the comparison is real");
        let evening = load_at(&vault, pinned_today(), None, Some(at(21, 0)));
        assert_eq!(format!("{:?}", evening.moved), format!("{:?}", plain.moved), "moved");
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T4a review m-1 (guard): the page's moment is cut to the minute, as the plan's is, so a task
    /// due 10:00:30 seen at 10:00:45 is still open and not labelled Overdue.
    #[test]
    fn the_page_moment_is_truncated_to_the_minute() {
        let vault = probe_vault("minute");
        put_probe(&vault, "ds-probe", "Probe", Some(1.0), "low", "2026-08-28T10:00:30", 3, "");
        let m = TODAY.at(10, 0, 45, 0);
        let groups = groups_at(&vault, m);
        let label = groups.iter().find(|(_, rows)| rows.iter().any(|s| s == "ds-probe")).map(|(l, _)| l.clone());
        assert_eq!(label.as_deref(), Some("Due today"), "the plan treats it as open at 10:00");
        let _ = std::fs::remove_dir_all(&vault);
    }

    // ---- Deadline ordering T4c review (plan section 9, 2026-10-25): rounding and Quinn's rulings. ----

    /// I-1: work rounds up and available time rounds down to the tenth, so 180 against 179 minutes
    /// never reads as fitting.
    #[test]
    fn the_reason_never_reads_as_fitting_at_180_against_179() {
        let vault = probe_vault("t4c-round");
        put_probe(&vault, "ds-y", "Y", Some(3.0), "low", DUE, 3, "");
        let walk = load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit;
        assert_eq!(walk.iter().map(|w| (w.work_minutes, w.available_minutes)).collect::<Vec<_>>(), [(180, 179)], "setup");
        assert_eq!(fit_of(&vault, at(21, 0), "ds-y").1, some("3.0h left; you have 2.9h before it's due."));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// Quinn: an item that cannot fit alone reads "Won't fit" even with a placeholder ahead of it.
    #[test]
    fn an_item_that_cannot_fit_alone_says_wont_fit_despite_a_placeholder_ahead() {
        let vault = probe_vault("t4c-alone");
        put_probe(&vault, "ds-x", "X", Some(1.0), "unset", DUE, 5, "");
        put_probe(&vault, "ds-y", "Y", Some(3.0), "low", DUE, 3, "");
        let walk = load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit;
        let y = walk.iter().find(|w| w.slug == "ds-y").expect("setup: Y is named");
        assert!(y.work_minutes > y.available_minutes, "setup: Y cannot fit alone");
        assert!(y.prefix.iter().any(|s| s == "ds-x"), "setup: the placeholder is in Y's prefix");
        assert_eq!(fit_of(&vault, at(21, 0), "ds-y").0, some("Won't fit before 11:59 pm"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T4c ruling: a bare date with a placeholder in the prefix reads "May not fit by <day>".
    #[test]
    fn a_bare_date_with_a_placeholder_in_the_prefix_reads_may_not_fit_by_the_day() {
        let vault = probe_vault("t4c-bare");
        put_probe(&vault, "ds-x", "X", Some(1.0), "unset", "2026-08-29", 5, "");
        put_probe(&vault, "ds-y", "Y", Some(18.5), "low", "2026-08-29", 3, "");
        let walk = load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit;
        let y = walk.iter().find(|w| w.slug == "ds-y").expect("setup: Y is named");
        assert!(y.work_minutes <= y.available_minutes, "setup: Y fits alone ({y:?})");
        assert_eq!(
            fit_of(&vault, at(21, 0), "ds-y").0,
            some("May not fit by Sat \u{b7} depends on 1 item with no time estimate yet")
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T4c ruling: an item that is itself a placeholder reads "no time estimate yet", whatever else
    /// is in its prefix.
    #[test]
    fn a_placeholder_with_another_in_its_prefix_reads_no_time_estimate_yet() {
        let vault = probe_vault("t4c-own");
        put_probe(&vault, "ds-x", "X", Some(1.0), "unset", DUE, 5, "");
        put_probe(&vault, "ds-y", "Y", Some(2.5), "unset", DUE, 3, "");
        let walk = load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit;
        let y = walk.iter().find(|w| w.slug == "ds-y").expect("setup: Y is named");
        assert!(y.prefix.iter().any(|s| s == "ds-x"), "setup: another placeholder is in the prefix");
        assert_eq!(
            fit_of(&vault, at(21, 0), "ds-y").0,
            some("May not fit before 11:59 pm \u{b7} no time estimate yet")
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    // ---- Deadline ordering T1h: the nav's Overdue follows the clock (plan section 9, 2026-10-25). ----

    /// The probe's slug in the Overdue and This week views, and the nav's overdue count, at `m`.
    fn overdue_facts(vault: &Path, m: DateTime) -> (i64, bool, bool) {
        let view = |v: View| build_state(vault, v, TODAY, &zoned_at(m), None);
        let has = |s: &State| s.list.as_ref().unwrap().rows.iter().any(|r| r.slug == "ds-probe");
        let overdue = view(View::Overdue);
        let week = view(View::Week);
        (overdue.nav_counts.overdue.count, has(&overdue), has(&week))
    }

    /// T1h: a due time passed today is overdue in the nav count, the Overdue view and not This week.
    #[test]
    fn a_due_time_passed_today_is_overdue_in_the_nav() {
        let vault = scratch_s1("t1h");
        let (before_count, before_listed, before_week) = overdue_facts(&vault, at(9, 0));
        assert!(!before_listed && !before_week, "setup: no probe yet");
        put_probe(&vault, "ds-probe", "Probe", Some(1.0), "low", "2026-08-28T10:00", 3, "");
        let (early_count, early_listed, early_week) = overdue_facts(&vault, at(9, 0));
        assert_eq!(early_count, before_count, "09:00: not yet due, so not counted overdue");
        assert!(!early_listed, "09:00: not in the Overdue view");
        assert!(early_week, "setup: at 09:00 the probe is in This week");
        let (late_count, late_listed, late_week) = overdue_facts(&vault, at(15, 0));
        assert_eq!(late_count, before_count + 1, "15:00: counted in nav_counts.overdue");
        assert!(late_listed, "15:00: listed in the Overdue view");
        assert!(!late_week, "15:00: not in This week");
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T1h (guard): with no moment the horizon goes by date, so the probe is not overdue on D.
    #[test]
    fn with_no_moment_the_horizon_goes_by_date() {
        let vault = scratch_s1("t1h-date");
        let base = nav_counts(&load(&vault, pinned_today()), TODAY, 0, 0, 0, 0).overdue.count;
        put_probe(&vault, "ds-probe", "Probe", Some(1.0), "low", "2026-08-28T10:00", 3, "");
        let l = load(&vault, pinned_today());
        assert_eq!(nav_counts(&l, TODAY, 0, 0, 0, 0).overdue.count, base, "counted by date: not overdue on D");
        assert!(!ranked_list(&l, TODAY, "overdue", &[]).rows.iter().any(|r| r.slug == "ds-probe"));
        assert!(ranked_list(&l, TODAY, "week", &[]).rows.iter().any(|r| r.slug == "ds-probe"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// T4c/T1h review minor 3: an item that is its own placeholder AND cannot fit alone reads the
    /// placeholder line (the rule order puts "own placeholder" first), not "Won't fit".
    #[test]
    fn a_placeholder_that_cannot_fit_alone_reads_no_time_estimate_yet() {
        for (name, hours, confidence) in [("t4c-nohours", None, "low"), ("t4c-unset", Some(1.0), "unset")] {
            let vault = probe_vault(name);
            put_probe(&vault, "ds-y", "Y", hours, confidence, "2026-08-28T21:30", 3, "");
            let walk = load_at(&vault, pinned_today(), None, Some(at(21, 0))).plan.wont_fit;
            let y = walk.iter().find(|w| w.slug == "ds-y").expect("setup: Y is named");
            assert!(y.work_minutes > y.available_minutes, "setup: Y cannot fit alone ({y:?})");
            assert_eq!(
                fit_of(&vault, at(21, 0), "ds-y").0,
                some("May not fit before 9:30 pm \u{b7} no time estimate yet"),
                "{name}"
            );
            let _ = std::fs::remove_dir_all(&vault);
        }
    }

    /// Review minor 4: a task due exactly at the moment is overdue (`due <= m`), not in This week.
    #[test]
    fn a_task_due_exactly_at_the_moment_is_overdue_in_the_nav() {
        let vault = scratch_s1("t1h-exact");
        let (base, _, _) = overdue_facts(&vault, at(15, 0));
        put_probe(&vault, "ds-probe", "Probe", Some(1.0), "low", "2026-08-28T15:00", 3, "");
        let (count, listed, in_week) = overdue_facts(&vault, at(15, 0));
        assert_eq!(count, base + 1, "counted in nav_counts.overdue at exactly the due moment");
        assert!(listed, "listed in the Overdue view");
        assert!(!in_week, "not in This week");
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// Review minor 4: a bare date is overdue only from 23:59, so it is not overdue at 21:00.
    #[test]
    fn a_bare_date_is_not_overdue_at_nine_pm() {
        let vault = scratch_s1("t1h-bare");
        let (base, _, _) = overdue_facts(&vault, at(21, 0));
        put_probe(&vault, "ds-probe", "Probe", Some(1.0), "low", "2026-08-28", 3, "");
        let (count, listed, _) = overdue_facts(&vault, at(21, 0));
        assert_eq!(count, base, "a bare date is not counted overdue at 21:00");
        assert!(!listed, "and is not in the Overdue view");
        let _ = std::fs::remove_dir_all(&vault);
    }
}

/// v0.4.0 T3: the `courses` read-model field (v0.4.0 note §7, N7, M1). Every vault here is a
/// scratch directory holding invented courses; the three oracle fixtures are only read in place,
/// by `build_state`, which never writes. The tests read the serialised payload, the bytes the page
/// receives, so a key's presence, absence and `null` are all pinned.
#[cfg(test)]
mod courses_tests {
    use super::tests::{pinned_now, TODAY};
    use super::*;
    use serde_json::Value;
    use std::path::PathBuf;

    /// A scratch vault: no classes in an 08:00-18:00 window every day, a two-hour session cap, and
    /// empty `tasks/` and `courses/` folders.
    fn course_vault(name: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("knowlu-courses-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["config", "tasks", "state", "courses"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        std::fs::write(
            dir.join("config").join("week_template.yaml"),
            "day_start: \"08:00\"\nday_end: \"18:00\"\nclasses:\n  mon: []\n  tue: []\n  wed: []\n  thu: []\n  \
             fri: []\n  sat: []\n  sun: []\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("config").join("planning.yaml"),
            "daily_effort_budget: 4.0\nslice_hours: 2.0\ndaily_approval_budget: 15\nrecurring: []\n",
        )
        .unwrap();
        dir
    }

    /// `courses/<stem>.md` with this frontmatter, written straight into the scratch vault.
    fn put_course(v: &Path, stem: &str, front: &str) {
        std::fs::write(v.join("courses").join(format!("{stem}.md")), format!("---\n{front}---\n\nInvented for a test.\n"))
            .unwrap();
    }

    /// A one-hour task note for `course`, due `due` (no `due:` line for `None`), with this `status`.
    fn put_task(v: &Path, slug: &str, course: &str, due: Option<&str>, status: &str) {
        let due = due.map(|d| format!("due: {d}\n")).unwrap_or_default();
        std::fs::write(
            v.join("tasks").join(format!("{slug}.md")),
            format!(
                "---\ntitle: \"Invented {slug}\"\ncourse: {course}\n{due}effort_hours: 1.0\nimportance: 3\n\
                 status: {status}\nprogress: 0\n---\n\nBody.\n"
            ),
        )
        .unwrap();
    }

    fn state(v: &Path) -> State {
        build_state(v, View::Today, TODAY, &pinned_now(), None)
    }

    /// The `courses` array exactly as the page receives it, or `None` when the key is absent.
    fn courses_json(v: &Path) -> Option<Vec<Value>> {
        let json: Value = serde_json::from_str(&state_json(&state(v))).unwrap();
        json.get("courses").map(|c| c.as_array().expect("courses is an array").clone())
    }

    /// [`courses_json`], which must be present.
    fn entries(v: &Path) -> Vec<Value> {
        courses_json(v).expect("the payload carries a courses key")
    }

    /// One string field of every entry, in order; `None` is a JSON `null`, and a missing key panics.
    fn column(entries: &[Value], key: &str) -> Vec<Option<String>> {
        entries
            .iter()
            .map(|e| e.get(key).unwrap_or_else(|| panic!("an entry without {key}: {e}")).as_str().map(str::to_string))
            .collect()
    }

    /// The entry whose `slug` is `slug`.
    fn entry<'a>(entries: &'a [Value], slug: &str) -> &'a Value {
        entries.iter().find(|e| e["slug"] == slug).unwrap_or_else(|| panic!("no entry for {slug}: {entries:?}"))
    }

    fn some(words: &[&str]) -> Vec<Option<String>> {
        words.iter().map(|w| Some(w.to_string())).collect()
    }

    #[test]
    fn courses_absent_without_a_courses_folder() {
        for fixture in ["vault-s1", "vault-s1-migrated", "vault-full"] {
            let vault = Path::new("tests/fixtures").join(fixture);
            assert!(courses_json(&vault).is_none(), "{fixture}: no courses/, so no courses key");
        }
        let v = course_vault("absent");
        std::fs::remove_dir_all(v.join("courses")).unwrap();
        assert!(courses_json(&v).is_none(), "no courses/ folder");
        std::fs::create_dir_all(v.join("courses")).unwrap();
        assert!(courses_json(&v).is_none(), "an empty courses/ folder");
        put_course(&v, "abc-101", "title: \"ABC 101\"\n");
        assert_eq!(courses_json(&v).map(|c| c.len()), Some(1), "one course note, one entry: the key is skipped only when empty");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn courses_ordered_by_title_slotted_by_slug() {
        let v = course_vault("order");
        // Slug order abc, def, ghi; title order, case folded, ghi, def, abc.
        put_course(&v, "abc-101", "title: \"Zoology\"\n");
        put_course(&v, "def-202", "title: \"botany\"\nname: \"Botany of the Invented Plains\"\n");
        put_course(&v, "ghi-303", "title: \"Astronomy\"\n");
        let got = entries(&v);
        assert_eq!(column(&got, "slug"), some(&["ghi-303", "def-202", "abc-101"]), "(title lowercased, title, slug) order");
        assert_eq!(column(&got, "slot"), some(&["c3", "c2", "c1"]), "slots follow slug order");
        assert_eq!(column(&got, "title"), some(&["Astronomy", "botany", "Zoology"]));
        assert_eq!(column(&got, "name"), vec![None, Some("Botany of the Invented Plains".to_string()), None]);
        for e in &got {
            let mut keys: Vec<&str> = e.as_object().unwrap().keys().map(String::as_str).collect();
            keys.sort_unstable();
            assert_eq!(keys, ["codes", "name", "slot", "slug", "standing", "status", "title"], "note §7's shape: {e}");
        }
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_retitle_keeps_the_slot() {
        let v = course_vault("retitle");
        put_course(&v, "abc-101", "title: \"Ceramics\"\n");
        put_course(&v, "def-202", "title: \"Botany\"\n");
        put_course(&v, "ghi-303", "title: \"Astronomy\"\n");
        let slots = |got: &[Value]| -> BTreeMap<String, String> {
            got.iter().map(|e| (e["slug"].as_str().unwrap().to_string(), e["slot"].as_str().unwrap().to_string())).collect()
        };
        let before = entries(&v);
        assert_eq!(column(&before, "slug"), some(&["ghi-303", "def-202", "abc-101"]));
        put_course(&v, "abc-101", "title: \"Acoustics\"\n");
        let after = entries(&v);
        assert_eq!(column(&after, "slug"), some(&["abc-101", "ghi-303", "def-202"]), "the retitle moves it in title order");
        assert_eq!(slots(&after), slots(&before), "but every colour slot is its slug's");
        assert_eq!(slots(&after)["abc-101"], "c1");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn the_seventeenth_course_wraps_to_c1() {
        let v = course_vault("seventeen");
        for n in 1..=17 {
            put_course(&v, &format!("abc-1{n:02}"), &format!("title: \"ABC 1{n:02}\"\n"));
        }
        let got = entries(&v);
        assert_eq!(got.len(), 17);
        for n in 1..=17 {
            let slug = format!("abc-1{n:02}");
            assert_eq!(entry(&got, &slug)["slot"], format!("c{}", (n - 1) % 16 + 1).as_str(), "{slug}");
        }
        assert_eq!(entry(&got, "abc-117")["slot"], "c1", "the seventeenth wraps");
        let first: std::collections::BTreeSet<&str> =
            got.iter().filter(|e| e["slug"] != "abc-117").map(|e| e["slot"].as_str().unwrap()).collect();
        assert_eq!(first.len(), 16, "sixteen courses, sixteen distinct colours");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn an_unreadable_course_note_is_skipped() {
        let v = course_vault("unreadable");
        std::fs::write(v.join("courses").join("aaa-000.md"), "---\ntitle: [\n---\n\nBroken.\n").unwrap();
        put_course(&v, "bbb-111", "title: \"BBB 111\"\n");
        let got = entries(&v);
        assert_eq!(column(&got, "slug"), some(&["bbb-111"]), "the broken note has no entry");
        assert_eq!(column(&got, "slot"), some(&["c1"]), "and takes no slot");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_course_without_status_is_present_and_active() {
        let v = course_vault("status");
        // No title and no status: present, titled by its slug, status null (active, M1).
        put_course(&v, "abc-101", "id: crs_0000000001\n");
        put_course(&v, "def-202", "title: \"DEF 202\"\nstatus: active\n");
        put_course(&v, "ghi-303", "title: \"GHI 303\"\nstatus: dropped\n");
        // A `slug:` field names the course, whatever the file is called.
        put_course(&v, "renamed-file", "title: \"JKL 404\"\nslug: jkl-404\n");
        let got = entries(&v);
        assert_eq!(column(&got, "slug"), some(&["abc-101", "def-202", "ghi-303", "jkl-404"]));
        assert_eq!(
            column(&got, "status"),
            vec![None, Some("active".to_string()), Some("dropped".to_string()), None],
            "status as written; null is active"
        );
        assert_eq!(column(&got, "title")[0].as_deref(), Some("abc-101"), "no title: the slug");
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Review fix 1: `status` is read as `commitments::active_courses` reads it (`commitments.rs`'s
    /// trim): blank is absent (active), and padding is not part of the word.
    #[test]
    fn a_blank_or_padded_status_reads_as_the_engine_reads_it() {
        let v = course_vault("trim");
        put_course(&v, "abc-101", "title: \"ABC 101\"\nstatus: \"  \"\n");
        put_course(&v, "def-202", "title: \"DEF 202\"\nstatus: \"active \"\n");
        put_course(&v, "ghi-303", "title: \"GHI 303\"\nstatus: \" dropped\"\n");
        let got = entries(&v);
        assert_eq!(column(&got, "slug"), some(&["abc-101", "def-202", "ghi-303"]));
        assert_eq!(
            column(&got, "status"),
            vec![None, Some("active".to_string()), Some("dropped".to_string())],
            "blank reads as absent (active); padding is trimmed"
        );
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Review fix 2: two notes naming one slug are one course, the first in file-name order, as
    /// `commitments::active_courses` keeps one per slug; the second takes no slot.
    #[test]
    fn two_notes_with_one_slug_give_one_entry() {
        let v = course_vault("duplicate");
        put_course(&v, "aaa-copy", "title: \"First by file name\"\nslug: def-202\n");
        put_course(&v, "abc-101", "title: \"ABC 101\"\n");
        put_course(&v, "def-202", "title: \"DEF 202\"\n");
        let got = entries(&v);
        assert_eq!(column(&got, "slug"), some(&["abc-101", "def-202"]), "one entry per slug");
        assert_eq!(column(&got, "title"), some(&["ABC 101", "First by file name"]), "the first note in file-name order");
        assert_eq!(column(&got, "slot"), some(&["c1", "c2"]), "the second note takes no slot");
        assert_eq!(entries(&v), got, "and reads the same twice");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn standing_is_status_word_of_the_courses_tasks() {
        let v = course_vault("standing");
        let slugs = ["abc-101", "def-202", "ghi-303", "jkl-404", "mno-505", "pqr-606", "stu-707"];
        for slug in slugs {
            put_course(&v, slug, &format!("title: \"{}\"\n", slug.to_uppercase().replace('-', " ")));
        }
        // TODAY is Fri 2026-08-28; a one-hour task's slack is (its due date - 1 day) - today.
        put_task(&v, "late", "abc-101", Some("2026-08-27"), "active"); // -2: behind
        put_task(&v, "far", "abc-101", Some("2026-09-07"), "active"); // 9, but the minimum wins
        put_task(&v, "close", "def-202", Some("2026-08-29"), "active"); // 0: tight
        put_task(&v, "mid", "ghi-303", Some("2026-09-01"), "active"); // 3: steady
        put_task(&v, "later", "jkl-404", Some("2026-09-07"), "active"); // 9: ahead
        put_task(&v, "undated", "mno-505", None, "active"); // 999: ahead, as the vault-wide word
        put_task(&v, "finished", "pqr-606", Some("2026-08-27"), "done"); // no open task: null
        put_task(&v, "orphan", "zzz-999", Some("2026-08-27"), "active"); // no course note: no entry
        let got = entries(&v);
        let words: Vec<Option<String>> = slugs.iter().map(|s| entry(&got, s)["standing"].as_str().map(str::to_string)).collect();
        assert_eq!(words, [some(&["behind", "tight", "steady", "ahead", "ahead"]), vec![None, None]].concat());
        assert!(got.iter().all(|e| e.get("standing").is_some()), "null, never absent");
        assert!(got.iter().all(|e| e["slug"] != "zzz-999"), "a task's course without a note is no entry");
        // The vault-wide word's own rule, over the course's open tasks alone.
        let l = load(&v, TODAY);
        for e in &got {
            let slug = e["slug"].as_str().unwrap();
            let mine: Vec<Task> = l.ranked.iter().filter(|t| t.course.as_deref() == Some(slug)).cloned().collect();
            let want = (!mine.is_empty()).then(|| status_word(runway_days(&mine, TODAY, &l.cal)).to_string());
            assert_eq!(e["standing"].as_str().map(str::to_string), want, "{slug}");
        }
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn codes_are_code_tables_claims_for_the_slug() {
        let v = course_vault("codes");
        // The wizard's note (`app/src/scaffold.rs`): titled by the code, the school's name, the LMS key.
        put_course(
            &v,
            "ghi-303",
            "title: \"GHI 303\"\nname: \"Invented Studies\"\nslug: ghi-303\ncode: \"UAGHI303Fall2026\"\nstatus: active\n",
        );
        // A long title carries its code at the front.
        put_course(&v, "abc-101", "title: \"ABC 101 \u{2013} Intro\"\n");
        // Only an LMS `code:` names this one.
        put_course(&v, "seminar", "title: \"Invented Seminar\"\ncode: \"202640-JKL-404-101\"\n");
        // Only `config/ingest.yaml`'s `course_map` names this one.
        put_course(&v, "studio", "title: \"Invented Studio\"\n");
        std::fs::write(v.join("config").join("ingest.yaml"), "course_map:\n  \"PQR 505\": studio\n").unwrap();
        // Two notes claim one code: `code_table` drops it from both and keeps its warning to itself.
        put_course(&v, "lab-a", "title: \"STU 606\"\n");
        put_course(&v, "lab-b", "title: \"STU 606 Lab\"\n");
        let (table, warnings) = crate::commitments::code_table(&v);
        assert!(warnings.iter().any(|w| w.contains("STU606")), "setup: the clash warns: {warnings:?}");
        let s = state(&v);
        let json: Value = serde_json::from_str(&state_json(&s)).unwrap();
        let got = json["courses"].as_array().cloned().unwrap_or_default();
        let codes = |slug: &str| -> Vec<String> {
            let list = entry(&got, slug)["codes"].as_array().unwrap_or_else(|| panic!("{slug}: codes is an array"));
            list.iter().map(|c| c.as_str().unwrap().to_string()).collect()
        };
        assert_eq!(codes("abc-101"), ["ABC101"], "a long title");
        assert_eq!(codes("ghi-303"), ["GHI303"], "the wizard's note");
        assert_eq!(codes("seminar"), ["JKL404"], "an LMS code:");
        assert_eq!(codes("studio"), ["PQR505"], "a course_map key");
        assert!(codes("lab-a").is_empty() && codes("lab-b").is_empty(), "a dropped code is nobody's");
        for e in &got {
            let slug = e["slug"].as_str().unwrap();
            let claims: Vec<String> = table.iter().filter(|(_, owner)| owner.as_str() == slug).map(|(c, _)| c.clone()).collect();
            assert_eq!(codes(slug), claims, "{slug}: exactly code_table's claims, in its order");
        }
        assert!(!s.warnings.iter().any(|w| w.contains("STU606")), "code_table's warnings stay where they are: {:?}", s.warnings);
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn revision_changes_when_a_course_note_changes() {
        let v = course_vault("revision");
        put_course(&v, "abc-101", "title: \"ABC 101\"\n");
        let first = state(&v).revision;
        assert_eq!(state(&v).revision, first, "an unchanged vault keeps its revision");
        put_course(&v, "abc-101", "title: \"ABC 101 \u{2013} Intro\"\n");
        let retitled = state(&v).revision;
        assert_ne!(retitled, first, "a retitled course repaints");
        put_course(&v, "abc-101", "title: \"ABC 101 \u{2013} Intro\"\nstatus: dropped\n");
        assert_ne!(state(&v).revision, retitled, "a status change repaints");
        let _ = std::fs::remove_dir_all(&v);
    }

    // --- T-21 (v0.4.3 D8): a class keeps the colour it first had --------------------------------

    /// A class note as the wizard writes it (an `id:`, a title, a status), and, when `ts` is given,
    /// its `create` journal record at that `ts`, as `write::create` journals it.
    fn class(v: &Path, stem: &str, status: &str, ts: Option<&str>) {
        let id = format!("crs_{}", stem.replace('-', ""));
        put_course(v, stem, &format!("id: {id}\ntitle: \"{}\"\nstatus: {status}\n", stem.to_uppercase()));
        if let Some(ts) = ts {
            plant_create(v, &format!("courses/{stem}.md"), Some(&id), ts, "d");
        }
    }

    /// One `create` record for `path`, at an exact `ts`, from `device`.
    fn plant_create(v: &Path, path: &str, id: Option<&str>, ts: &str, device: &str) {
        let mut spec = crate::journal::NewRecord::new("create", path, crate::journal::HUMAN_ACTOR, "dashboard");
        spec.id = id;
        spec.ts = Some(ts.to_string());
        spec.device = Some(device.to_string());
        crate::journal::Journal::new(v).append(&mut crate::journal::make_record(spec).unwrap()).unwrap();
    }

    /// `rank`'s one call, by hand: the order file from the whole journal.
    fn order(v: &Path) -> bool {
        let records = crate::journal::Journal::new(v).read(None, None);
        write_course_order(v, &records).unwrap()
    }

    fn order_file(v: &Path) -> Option<String> {
        std::fs::read_to_string(v.join("state").join("course-order.json")).ok()
    }

    /// Every entry's slot, by slug.
    fn slots(v: &Path) -> BTreeMap<String, String> {
        entries(v).iter().map(|e| (e["slug"].as_str().unwrap().to_string(), e["slot"].as_str().unwrap().to_string())).collect()
    }

    fn slot_of(v: &Path, slug: &str) -> String {
        slots(v)[slug].clone()
    }

    /// Seventeen wizard-made classes, `abc-101` to `abc-117`, all created on one day, and their order file.
    fn seventeen(v: &Path) {
        for n in 1..=17 {
            class(v, &format!("abc-1{n:02}"), "active", Some(&format!("2026-08-20T12:00:{n:02}.000Z")));
        }
        assert!(order(v));
    }

    #[test]
    fn a_wizard_made_vault_keeps_its_slots_with_and_without_the_order_file() {
        let v = course_vault("t21-wizard");
        // The wizard writes them in its own order, a second apart, on one day.
        class(&v, "ghi-303", "active", Some("2026-08-20T12:00:01.000Z"));
        class(&v, "abc-101", "active", Some("2026-08-20T12:00:02.000Z"));
        class(&v, "def-202", "active", Some("2026-08-20T12:00:03.000Z"));
        let before = slots(&v);
        assert_eq!(before["abc-101"], "c1");
        assert_eq!(before["def-202"], "c2");
        assert_eq!(before["ghi-303"], "c3");
        assert!(order(&v), "a course note: the file is written");
        assert!(order_file(&v).is_some());
        assert_eq!(slots(&v), before, "one day, so slug order: today's slots");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_class_created_a_day_later_takes_the_next_slot_and_moves_no_other() {
        let v = course_vault("t21-later");
        class(&v, "abc-101", "active", Some("2026-08-20T12:00:01.000Z"));
        class(&v, "ghi-303", "active", Some("2026-08-20T12:00:02.000Z"));
        order(&v);
        let before = slots(&v);
        assert_eq!((before["abc-101"].as_str(), before["ghi-303"].as_str()), ("c1", "c2"));
        class(&v, "def-202", "active", Some("2026-08-21T12:00:00.000Z"));
        order(&v);
        let after = slots(&v);
        assert_eq!(after["def-202"], "c3", "the new class takes the next slot");
        assert_eq!((after["abc-101"].as_str(), after["ghi-303"].as_str()), ("c1", "c2"), "and moves no other");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn ending_a_class_moves_no_colour_in_sixteen_or_fewer() {
        let v = course_vault("t21-sixteen");
        for n in 1..=16 {
            class(&v, &format!("abc-1{n:02}"), "active", Some(&format!("2026-08-20T12:00:{n:02}.000Z")));
        }
        order(&v);
        let before = slots(&v);
        for n in 1..=16 {
            let stem = format!("abc-1{n:02}");
            class(&v, &stem, "archived", None);
            assert_eq!(slots(&v), before, "ending {stem} moves no colour");
            class(&v, &stem, "active", None);
            assert_eq!(slots(&v), before, "making {stem} current restores every colour");
        }
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Re-review N1, the second case: seventeen active classes leave no free slot, so the
    /// seventeenth shares c1; ending the fifth frees c5, and the seventeenth moves into it.
    #[test]
    fn with_seventeen_active_ending_the_fifth_moves_the_seventeenth_to_c5() {
        let v = course_vault("t21-fifth");
        seventeen(&v);
        let before = slots(&v);
        assert_eq!(before["abc-117"], "c1", "no free slot: the seventeenth keeps its own");
        class(&v, "abc-105", "archived", None);
        let ended = slots(&v);
        assert_eq!(ended["abc-117"], "c5", "the slot the fifth freed");
        assert_eq!(ended["abc-105"], "c5", "an ended class keeps its own");
        for (slug, slot) in &before {
            if slug != "abc-117" {
                assert_eq!(&ended[slug], slot, "{slug} does not move");
            }
        }
        class(&v, "abc-105", "active", None);
        assert_eq!(slots(&v), before, "Make current restores every colour");
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Re-review N1, the first case: ending the class that holds a bumped class's own slot gives
    /// the bumped class its own slot back.
    #[test]
    fn ending_the_class_that_held_a_bumped_classs_slot_gives_it_back() {
        let v = course_vault("t21-bumped");
        seventeen(&v);
        let before = slots(&v);
        class(&v, "abc-105", "archived", None);
        let bumped = slots(&v);
        assert_eq!(bumped["abc-117"], "c5", "setup: the seventeenth is bumped from c1 to c5");
        class(&v, "abc-101", "archived", None);
        let back = slots(&v);
        assert_eq!(back["abc-117"], "c1", "its own slot, back");
        assert_eq!(back["abc-101"], "c1", "the ended class keeps its own");
        for (slug, slot) in &bumped {
            if slug != "abc-117" {
                assert_eq!(&back[slug], slot, "{slug} does not move");
            }
        }
        class(&v, "abc-101", "active", None);
        assert_eq!(slots(&v), bumped, "Make current on the first restores the colours from before it");
        class(&v, "abc-105", "active", None);
        assert_eq!(slots(&v), before, "and on the fifth, every colour from the start");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn a_note_with_no_create_record_goes_after_the_dated_ones_by_slug() {
        let v = course_vault("t21-undated");
        class(&v, "abc-101", "active", None);
        class(&v, "aaa-000", "active", None);
        class(&v, "ghi-303", "active", Some("2026-08-20T12:00:01.000Z"));
        class(&v, "def-202", "active", Some("2026-08-20T12:00:02.000Z"));
        order(&v);
        let got = slots(&v);
        assert_eq!(
            [&got["def-202"], &got["ghi-303"], &got["aaa-000"], &got["abc-101"]],
            ["c1", "c2", "c3", "c4"],
            "the dated ones by (date, slug), then the rest by slug"
        );
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn with_no_order_file_or_an_unreadable_one_the_slots_follow_slug_order() {
        let v = course_vault("t21-nofile");
        class(&v, "ghi-303", "active", Some("2026-08-19T12:00:00.000Z"));
        class(&v, "abc-101", "active", Some("2026-08-20T12:00:00.000Z"));
        let by_slug = slots(&v);
        assert_eq!((by_slug["abc-101"].as_str(), by_slug["ghi-303"].as_str()), ("c1", "c2"), "no file: slug order");
        order(&v);
        assert_eq!(slot_of(&v, "ghi-303"), "c1", "setup: the file puts the earlier class first");
        std::fs::write(v.join("state").join("course-order.json"), "not json\n").unwrap();
        assert_eq!(slots(&v), by_slug, "an unreadable file reads as none");
        let _ = std::fs::remove_dir_all(&v);
    }

    /// The file's bytes: each slug with the vault-local date of its note's first `create` record,
    /// found by the note's `id`, else by its path; a note with none is left out.
    #[test]
    fn the_order_file_holds_each_slug_with_its_first_create_date_in_the_vaults_zone() {
        let v = course_vault("t21-file");
        std::fs::write(v.join("config").join("ingest.yaml"), "timezone: America/Chicago\n").unwrap();
        // 03:00 UTC on the 21st is 22:00 on the 20th in Chicago.
        class(&v, "abc-101", "active", Some("2026-08-21T03:00:00.000Z"));
        // A later `create` for the same id is not the first.
        plant_create(&v, "courses/abc-101.md", Some("crs_abc101"), "2026-08-25T12:00:00.000Z", "d");
        // Moved since: found by its id.
        put_course(&v, "renamed", "id: crs_def202\nslug: def-202\ntitle: \"DEF 202\"\n");
        plant_create(&v, "courses/def-202.md", Some("crs_def202"), "2026-08-22T12:00:00.000Z", "d");
        // No id: found by its path.
        put_course(&v, "ghi-303", "title: \"GHI 303\"\n");
        plant_create(&v, "courses/ghi-303.md", None, "2026-08-23T12:00:00.000Z", "d");
        // No record at all, and a record for a note that is not a course.
        put_course(&v, "jkl-404", "id: crs_jkl404\ntitle: \"JKL 404\"\n");
        plant_create(&v, "tasks/x.md", Some("crs_jkl404x"), "2026-08-19T12:00:00.000Z", "d");
        assert!(order(&v));
        assert_eq!(
            order_file(&v).as_deref(),
            Some("{\"abc-101\": \"2026-08-20\", \"def-202\": \"2026-08-22\", \"ghi-303\": \"2026-08-23\"}\n")
        );
        let temps: Vec<String> = std::fs::read_dir(v.join("state"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(temps.is_empty(), "written beside and renamed over: {temps:?}");
        let _ = std::fs::remove_dir_all(&v);
    }

    #[test]
    fn the_order_file_is_written_only_when_courses_holds_a_note() {
        let v = course_vault("t21-none");
        assert!(!order(&v), "an empty courses/ folder");
        std::fs::remove_dir_all(v.join("courses")).unwrap();
        assert!(!order(&v), "no courses/ folder");
        assert!(order_file(&v).is_none());
        for fixture in ["vault-s1", "vault-s1-migrated", "vault-full"] {
            let vault = Path::new("tests/fixtures").join(fixture);
            let records = crate::journal::Journal::new(&vault).read(None, None);
            assert!(course_order(&vault, &records).is_none(), "{fixture}: no course note, so no file");
        }
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Note §8 item 5: two desktops compute one class order. A pulled record keeps the `ts` the
    /// other desktop wrote, so a vault that holds the same records, appended in another order and
    /// from two devices, writes the same bytes.
    #[test]
    fn two_desktops_compute_one_order() {
        let (a, b) = (course_vault("t21-desk-a"), course_vault("t21-desk-b"));
        for v in [&a, &b] {
            class(v, "abc-101", "active", None);
            class(v, "def-202", "active", None);
        }
        let first = ("courses/def-202.md", "crs_def202", "2026-08-20T12:00:00.000Z", "laptop");
        let second = ("courses/abc-101.md", "crs_abc101", "2026-08-21T09:00:00.000Z", "desktop");
        for (path, id, ts, device) in [first, second] {
            plant_create(&a, path, Some(id), ts, device);
        }
        for (path, id, ts, device) in [second, first] {
            plant_create(&b, path, Some(id), ts, device);
        }
        order(&a);
        order(&b);
        assert!(order_file(&a).is_some());
        assert_eq!(order_file(&a), order_file(&b), "one order on both desktops");
        assert_eq!(slots(&a), slots(&b));
        assert_eq!(slot_of(&a, "def-202"), "c1");
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    // --- T15 (v0.4.3 D9, "End this class"): the class's id on the page, and what ending reads as -

    /// A class note with an opaque `id:` (`course_` and ten hex digits, as `write::create` mints
    /// one for the wizard's note), `status: active`, and its `create` record at `ts`.
    fn class_with_id(v: &Path, stem: &str, hex: &str, ts: &str) {
        let id = format!("course_{hex}");
        put_course(v, stem, &format!("title: \"{}\"\nslug: {stem}\nstatus: active\nid: {id}\n", stem.to_uppercase()));
        plant_create(v, &format!("courses/{stem}.md"), Some(&id), ts, "d");
    }

    /// The class's `id` as the page reads it: its entry in the payload.
    fn id_of(v: &Path, slug: &str) -> String {
        let got = entries(v);
        let e = entry(&got, slug);
        e.get("id").and_then(Value::as_str).unwrap_or_else(|| panic!("{slug}: the entry carries no id: {e}")).to_string()
    }

    /// What `set_fields` does with `{"status": word}` on `target`: one literal through
    /// `write::write_literals`, with `console_ctx`'s context (the vault's own human token via
    /// `dashboard`).
    fn set_status(v: &Path, target: &str, word: &str) -> crate::write::WriteResult {
        let ctx = crate::write::WriteContext::new(crate::journal::read_human_actor(v).unwrap(), "dashboard");
        let literals = [("status".to_string(), word.to_string())];
        let mut journal = crate::journal::Journal::new(v);
        crate::write::write_literals(v, target, &literals, &ctx, &mut journal, &crate::write::WriteOpts::default()).unwrap()
    }

    /// Test 6: an entry carries the note's `id:` when it is an opaque id (`ids::is_id`), so the page
    /// can call `set_fields` on it. A note whose `id:` is not one (`id: physics`), or that has none,
    /// carries no `id` key at all, never a `null`, and keeps today's key set.
    #[test]
    fn a_class_entry_carries_its_opaque_id_and_no_other() {
        let v = course_vault("t15-id");
        put_course(&v, "abc-101", "id: course_0123456789\ntitle: \"ABC 101\"\nstatus: active\n");
        put_course(&v, "def-202", "id: physics\ntitle: \"DEF 202\"\n");
        put_course(&v, "ghi-303", "title: \"GHI 303\"\n");
        let got = entries(&v);
        assert_eq!(entry(&got, "abc-101")["id"], "course_0123456789");
        let today = ["codes", "name", "slot", "slug", "standing", "status", "title"];
        for (slug, with_id) in [("abc-101", true), ("def-202", false), ("ghi-303", false)] {
            let e = entry(&got, slug);
            let mut keys: Vec<&str> = e.as_object().unwrap().keys().map(String::as_str).collect();
            keys.sort_unstable();
            let mut want = today.to_vec();
            if with_id {
                want.push("id");
                want.sort_unstable();
            }
            assert_eq!(keys, want, "{slug}: {e}");
        }
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Review M2 (contract-reviewer): two class notes carrying one opaque id, as a note copied by
    /// hand does until `rank` re-ids the later one, give two entries with no `id` key, because the
    /// id resolves to the first note by path alone and the control on the other's page would write
    /// it. A third note with its own id keeps it, and once `ensure_ids` has run both carry their own.
    #[test]
    fn two_class_notes_with_one_id_carry_no_id_until_one_is_re_idd() {
        let v = course_vault("t15-copied-id");
        put_course(&v, "abc-101", "id: course_0000000101\ntitle: \"ABC 101\"\nslug: abc-101\nstatus: active\n");
        put_course(&v, "abc-102", "id: course_0000000101\ntitle: \"AAA 102\"\nslug: abc-102\nstatus: active\n");
        put_course(&v, "def-202", "id: course_0000000202\ntitle: \"DEF 202\"\n");
        let got = entries(&v);
        for slug in ["abc-101", "abc-102"] {
            assert!(entry(&got, slug).get("id").is_none(), "{slug}: one id on two notes is neither's: {}", entry(&got, slug));
        }
        assert_eq!(entry(&got, "def-202")["id"], "course_0000000202", "a note with its own id keeps it");

        // `rank`'s repair (`cli::run` calls it): the later path gets a fresh id, the first keeps its own.
        crate::ids::ensure_ids(&v, None);
        assert_eq!(id_of(&v, "abc-101"), "course_0000000101");
        let copy = id_of(&v, "abc-102");
        assert!(crate::ids::is_id(&copy) && copy != "course_0000000101", "{copy}");
        assert_eq!(id_of(&v, "def-202"), "course_0000000202");
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Test 5: an ended class reads as not current whether its status is quoted, as an amendment
    /// card writes it (`status: "archived"`), or bare, as the console writes it: the entry says
    /// `archived`, and the slot rule treats it as ended (it frees its slot for the seventeenth).
    #[test]
    fn an_archived_class_reads_as_not_current_quoted_or_bare() {
        for (form, written) in [("bare", "archived"), ("quoted", "\"archived\"")] {
            let v = course_vault(&format!("t15-archived-{form}"));
            seventeen(&v);
            assert_eq!(slot_of(&v, "abc-117"), "c1", "{form}: setup, no free slot");
            class(&v, "abc-105", written, None);
            let got = entries(&v);
            assert_eq!(entry(&got, "abc-105")["status"], "archived", "{form}");
            assert_eq!(entry(&got, "abc-117")["slot"], "c5", "{form}: the ended class freed its slot");
            assert_eq!(entry(&got, "abc-105")["slot"], "c5", "{form}: and keeps its own");
            let _ = std::fs::remove_dir_all(&v);
        }
    }

    /// Test 3: a class note with no `status:` line reads as current; ending it (by the id its entry
    /// carries) adds `status: archived`, and Undo leaves `status: active`, which reads as current too.
    #[test]
    fn a_class_with_no_status_line_and_the_one_undo_leaves_both_read_as_current() {
        let v = course_vault("t15-nostatus");
        put_course(&v, "abc-101", "id: course_0000000101\ntitle: \"ABC 101\"\n");
        assert_eq!(entry(&entries(&v), "abc-101")["status"], Value::Null, "no status line: current");
        let id = id_of(&v, "abc-101");
        assert_eq!(set_status(&v, &id, "archived").written.len(), 1);
        assert_eq!(entry(&entries(&v), "abc-101")["status"], "archived");
        assert_eq!(set_status(&v, &id, "active").written.len(), 1);
        assert_eq!(entry(&entries(&v), "abc-101")["status"], "active", "Undo: current again");
        let _ = std::fs::remove_dir_all(&v);
    }

    /// Test 9: ending a class through the console's write (by the id its entry carries), and making
    /// it current again, moves no colour, and the order file `rank` rewrites keeps its bytes.
    #[test]
    fn ending_a_class_through_the_write_moves_no_colour_and_no_order_byte() {
        let v = course_vault("t15-colours");
        class_with_id(&v, "ghi-303", "0000000303", "2026-08-20T12:00:01.000Z");
        class_with_id(&v, "abc-101", "0000000101", "2026-08-20T12:00:02.000Z");
        class_with_id(&v, "def-202", "0000000202", "2026-08-21T12:00:00.000Z");
        assert!(order(&v));
        let (file, before) = (order_file(&v), slots(&v));
        assert!(file.is_some());
        let id = id_of(&v, "ghi-303");
        for word in ["archived", "active"] {
            assert_eq!(set_status(&v, &id, word).written.len(), 1, "{word}");
            assert_eq!(entry(&entries(&v), "ghi-303")["status"], word);
            assert!(order(&v));
            assert_eq!(order_file(&v), file, "{word}: the order file's bytes");
            assert_eq!(slots(&v), before, "{word}: every slot");
        }
        let _ = std::fs::remove_dir_all(&v);
    }
}
