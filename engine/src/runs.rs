//! Run records and the rendered `runner-log.md` line. Port of `engine/runs.py`.
//!
//! Wave 7, plan Task 14. [`log_line`] landed a day early because `coursework::main` cannot append
//! its run-log line without it — the chain is
//! `coursework::main -> cli::append_run_log -> runs::log_line`.
//!
//! # Two rules here that look like implementation detail and are not
//!
//! - **[`SEQ`] is process-global, not vault-global**, and resets on every process start. The live
//!   records prove that is the behaviour rather than an accident. Deriving it from the ledger
//!   would produce values no existing record has.
//! - **A `start` without an `end` past grace is *crashed*; no `start` past grace is *missing*;
//!   inside grace is *late* — and a late run must not be acted on.** That is the 2026-08-26
//!   lesson, and [`expected_status`] is where it lives.
//!
//! # F11: the log line is rendered FROM the run record, by exactly one code path
//!
//! That path is [`log_line`], and it is also the only place that flattens a multi-line summary.
//! A WARN carrying an embedded newline — an events-pass traceback, say — would otherwise write two
//! physical lines into `runner-log.md`, and the second of them is not a log line at all:
//! `cli::line_status` would classify it by whatever its fifth space-separated token happened to be,
//! and the retention rule would then keep or drop it for the wrong reason.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

use crate::pystr;

use crate::journal::{device_name, now_ts};
use crate::ledger::{JsonlLedger, LedgerError, Record};

/// Python's `_SEQ = itertools.count(1)` — **process-global, not vault-global**, and a *different*
/// counter from `journal`'s.
///
/// It resets on every process start, and the live records prove that is the real behaviour rather
/// than an accident: the local runner's `end` record carries `"seq": 2` (one process wrote both
/// `start` and `end`) while the cloud runner's carries `"seq": 1` (separate invocations, each
/// restarting the count). Deriving it from the ledger instead would produce ever-growing values
/// that no existing record has.
static SEQ: AtomicI64 = AtomicI64::new(1);

fn next_seq() -> i64 {
    SEQ.fetch_add(1, Ordering::SeqCst)
}

/// `git rev-parse --short HEAD` in `vault`, with a 5-second timeout. **Never propagates.**
///
/// Every failure — git absent, not a repository, a hung index lock, a non-zero exit, empty output
/// — is `None`. The sha is provenance on a run record; losing it must never cost the run.
///
/// Rust's `Command` has no timeout, so this spawns and polls. The output is one short line, well
/// inside the pipe buffer, so reading it after the process exits cannot deadlock.
pub fn git_sha(vault: &Path) -> Option<String> {
    use crate::childproc::NoConsole;
    let mut child = Command::new("git")
        .no_console()
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(vault)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    };
    if !status.success() {
        return None;
    }
    let mut out = String::new();
    child.stdout.as_mut()?.read_to_string(&mut out).ok()?;
    let trimmed = crate::pystr::strip(&out);
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// `state/runs/` — the same `JsonlLedger` the journal uses, pointed at a different root.
pub struct Runs {
    ledger: JsonlLedger,
}

impl Runs {
    pub fn new(vault: &Path) -> Runs {
        Runs { ledger: JsonlLedger::new(vault.join("state").join("runs")) }
    }

    /// Appends, stamping `seq` only if the caller has not.
    pub fn append(&self, record: &mut Record) -> Result<(), LedgerError> {
        record.entry("seq".to_string()).or_insert_with(|| Value::from(next_seq()));
        self.ledger.append(record)
    }

    pub fn read(&mut self, since: Option<&str>) -> Vec<Record> {
        self.ledger.read(since, None)
    }
}

fn record_of(pairs: Vec<(&str, Value)>) -> Record {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn str_field(record: &Record, key: &str) -> String {
    record.get(key).map(crate::pystr::json_str).unwrap_or_default()
}

/// Open a run. The id is `<runner>-<the first 19 characters of the timestamp>Z`.
pub fn start_run(
    vault: &Path,
    runner: &str,
    now: Option<Timestamp>,
    device: Option<&str>,
    git: Option<&str>,
) -> String {
    let ts = now_ts(now);
    // `ts[:19]` — `2026-08-29T17:00:03.000Z` becomes `2026-08-29T17:00:03`, then `Z` is re-added.
    let stamp: String = ts.chars().take(19).collect();
    let run_id = format!("{runner}-{stamp}Z");
    let mut record = record_of(vec![
        ("run_id", Value::from(run_id.clone())),
        ("phase", Value::from("start")),
        ("runner", Value::from(runner)),
        ("device", Value::from(device.map(str::to_string).unwrap_or_else(device_name))),
        ("ts", Value::from(ts)),
        ("git_before", git.map(Value::from).unwrap_or(Value::Null)),
    ]);
    let _ = Runs::new(vault).append(&mut record);
    run_id
}

/// Record one step of a run.
///
/// `device` is on **every** phase so records sharing a timestamp keep insertion order under the
/// ledger's `(ts, device, seq)` sort — a `start`, `step` and `end` written in the same millisecond
/// stay in order.
pub fn add_step(
    vault: &Path,
    run_id: &str,
    name: &str,
    result: &str,
    counts: &[(&str, i64)],
    message: &str,
    now: Option<Timestamp>,
) {
    let mut record = record_of(vec![
        ("run_id", Value::from(run_id)),
        ("phase", Value::from("step")),
        ("ts", Value::from(now_ts(now))),
        ("device", Value::from(device_name())),
        ("name", Value::from(name)),
        ("result", Value::from(result)),
        ("counts", counts_value(counts)),
        ("message", Value::from(message)),
    ]);
    let _ = Runs::new(vault).append(&mut record);
}

pub fn counts_value(counts: &[(&str, i64)]) -> Value {
    Value::Object(
        counts.iter().map(|(k, v)| ((*k).to_string(), Value::from(*v))).collect(),
    )
}

/// `{"name": …, "result": …, "counts": {…}, "message": …}` — every key present, defaults filled.
///
/// A step handed in with only `name` and `result` comes back with an empty `counts` and an empty
/// `message`, which is what keeps the `end` record's shape constant no matter who built the step.
pub fn normalize_step(step: &Record) -> Record {
    record_of(vec![
        ("name", step.get("name").cloned().unwrap_or_else(|| Value::from(""))),
        ("result", step.get("result").cloned().unwrap_or_else(|| Value::from(""))),
        (
            "counts",
            match step.get("counts") {
                Some(Value::Object(map)) => Value::Object(map.clone()),
                // `dict(s.get("counts") or {})` — anything falsy becomes `{}`.
                _ => Value::Object(serde_json::Map::new()),
            },
        ),
        ("message", step.get("message").cloned().unwrap_or_else(|| Value::from(""))),
    ])
}

static RUN_ID_DAY: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"\d{4}-\d{2}-\d{2}").unwrap());

/// Close a run, folding in every `step` record it wrote plus any handed in directly.
///
/// **The `since` bound is a performance guard with teeth.** A run's own step records can only be
/// in its own day-file or the one before it (a run started before midnight UTC ending after it),
/// and `run_id` carries the date. Reading the whole runs history to fold them would make every run
/// cost the entire history — twice a day, forever. An id whose date does not parse falls back to
/// reading everything rather than folding nothing.
#[allow(clippy::too_many_arguments)]
pub fn end_run(
    vault: &Path,
    run_id: &str,
    result: &str,
    summary: &str,
    journal_records: i64,
    now: Option<Timestamp>,
    git: Option<&str>,
    steps: &[Record],
    runner: Option<&str>,
) -> Record {
    let mut runs = Runs::new(vault);
    // `date.fromisoformat(day) - timedelta(days=1)`. The regex matches `2026-13-45` happily and
    // the parse then fails, which is exactly Python's path to `since = None`.
    let since = RUN_ID_DAY.find(run_id).and_then(|found| {
        jiff::civil::Date::strptime("%Y-%m-%d", found.as_str())
            .ok()
            .and_then(|day| day.yesterday().ok())
            .map(|day| day.strftime("%Y-%m-%d").to_string())
    });
    let recorded: Vec<Record> = runs
        .read(since.as_deref())
        .into_iter()
        .filter(|r| str_field(r, "run_id") == run_id && str_field(r, "phase") == "step")
        .collect();
    let mut folded: Vec<Value> = recorded
        .iter()
        .map(|r| Value::Object(normalize_step(r)))
        .collect();
    folded.extend(steps.iter().map(|s| Value::Object(normalize_step(s))));

    // The caller (`cli::run`) knows the runner it was actually invoked as; an id derived from
    // `run_id` is the fallback for callers that only have the id.
    let resolved_runner = match runner {
        Some(name) => name.to_string(),
        // `run_id.split("-20", 1)[0]` — "<runner>-<YYYY-…>Z" becomes "<runner>".
        None => run_id.split("-20").next().unwrap_or(run_id).to_string(),
    };
    let mut end = record_of(vec![
        ("run_id", Value::from(run_id)),
        ("phase", Value::from("end")),
        ("runner", Value::from(resolved_runner)),
        ("ts", Value::from(now_ts(now))),
        ("device", Value::from(device_name())),
        ("result", Value::from(result)),
        ("summary", Value::from(summary)),
        ("git_after", git.map(Value::from).unwrap_or(Value::Null)),
        ("steps", Value::Array(folded)),
        ("journal_records", Value::from(journal_records)),
    ]);
    let _ = runs.append(&mut end);
    end
}

// ---------------------------------------------------------------------------------------------
// the expected-schedule check
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerConfig {
    pub name: String,
    pub times: Vec<String>,
    pub tz: String,
    pub grace_minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRow {
    pub runner: String,
    pub due: String,
    pub status: &'static str,
}

/// Read `config/runners.yaml`. A missing or malformed file degrades to no runners.
///
/// The `Err` arm is Python's uncaught `KeyError`/`ValueError` on a *well-formed* YAML file with a
/// bad entry — a runner with no `name`, or a `grace_minutes` that is not an integer. Python does
/// not catch those, and neither does this: a monitoring config that silently drops a runner is
/// worse than one that fails loudly, because the whole point of the file is noticing a runner that
/// did not fire.
pub fn load_runners_config(path: &Path) -> Result<Vec<RunnerConfig>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = match crate::pystr::read_text(path) {
        Ok(text) => text,
        Err(_) => return Ok(Vec::new()),
    };
    let data = match serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&text) {
        Ok(serde_yaml_ng::Value::Mapping(map)) => map,
        // A YAMLError, an empty document, or a non-mapping: all three are "no runners".
        _ => return Ok(Vec::new()),
    };
    let entries = match crate::yaml::get(&data, "runners") {
        Some(serde_yaml_ng::Value::Sequence(items)) => items.clone(),
        _ => Vec::new(),
    };
    let mut out = Vec::new();
    for entry in &entries {
        let map = match entry.as_mapping() {
            Some(map) => map,
            None => return Err("a runners.yaml entry is not a mapping".to_string()),
        };
        let name = match crate::yaml::get(map, "name") {
            Some(value) => crate::pystr::yaml_str(value),
            None => return Err("a runners.yaml entry has no name".to_string()),
        };
        let times = match crate::yaml::get(map, "times") {
            Some(serde_yaml_ng::Value::Sequence(items)) => {
                items.iter().map(crate::pystr::yaml_str).collect()
            }
            _ => Vec::new(),
        };
        let tz = match crate::yaml::get(map, "tz") {
            Some(value) => crate::pystr::yaml_str(value),
            None => "UTC".to_string(),
        };
        let grace_minutes = match crate::yaml::get(map, "grace_minutes") {
            Some(value) => crate::yaml::i64_of(value)
                .ok_or_else(|| format!("grace_minutes for {name} is not an int"))?,
            None => 30,
        };
        out.push(RunnerConfig { name, times, tz, grace_minutes });
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq)]
pub struct RunnerSettings {
    pub device: Option<String>,
    pub scheduler: crate::schedule::SchedulerMode,
}

/// The named runner entry's `device` and `scheduler` keys (cutover plan Task 1; Knowlu spec §3).
/// Neither engine's run reads them; `load_runners_config` ignores them (tested). A missing file,
/// entry or key yields the defaults: no device, `Script`.
pub fn runner_settings(path: &Path, name: &str) -> RunnerSettings {
    let default = RunnerSettings { device: None, scheduler: crate::schedule::SchedulerMode::Script };
    let Ok(text) = crate::pystr::read_text(path) else { return default };
    let Ok(doc) = serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&text) else { return default };
    let Some(entries) = doc.get("runners").and_then(|r| r.as_sequence()) else { return default };
    for e in entries {
        if e.get("name").and_then(|n| n.as_str()) == Some(name) {
            return RunnerSettings {
                device: e.get("device").and_then(|d| d.as_str()).map(|s| s.to_string()),
                scheduler: crate::schedule::SchedulerMode::parse(e.get("scheduler").and_then(|s| s.as_str())),
            };
        }
    }
    default
}

// ---------------------------------------------------------------------------------------------
// F-23: the update times (v0.4.3 note D6; docs/plans/2026-12-01-v043-f23-update-times-plan.md)
// ---------------------------------------------------------------------------------------------

/// `state/schedule-changed.json`: per runner, when its times were last saved (`at`) and the times
/// on the list without a break since before any save in the last 24 hours (`was`). Generated;
/// [`expected_status`] reads it.
pub const SCHEDULE_CHANGED: &str = "schedule-changed.json";

/// Every slot is a cloud judgment and a sign-in to each school site (D6, Question 3).
const MOST_TIMES: usize = 3;
const LEAST_GAP_MINUTES: i32 = 180;

const HAND_EDITED: &str =
    "The update times in this vault's settings file were edited by hand. Change them there.";
const CHANGES_MORE: &str = "Saving would change more of this vault's settings file than its update times, so nothing was saved.";

/// `HH:MM`, two digits each, 00:00 to 23:59, as minutes after midnight.
fn strict_minutes(t: &str) -> Option<i32> {
    let b = t.as_bytes();
    if b.len() != 5 || b[2] != b':' || ![0, 1, 3, 4].iter().all(|&i| b[i].is_ascii_digit()) {
        return None;
    }
    let digit = |i: usize| i32::from(b[i] - b'0');
    let (hour, minute) = (digit(0) * 10 + digit(1), digit(3) * 10 + digit(4));
    (hour <= 23 && minute <= 59).then_some(hour * 60 + minute)
}

/// A checked time as the Settings row says it (fmt.js `clock`): "12 PM", "7:30 AM".
fn said(minutes: i32) -> String {
    let (hour, minute) = (minutes / 60, minutes % 60);
    let twelve = if hour % 12 == 0 { 12 } else { hour % 12 };
    let mm = if minute == 0 { String::new() } else { format!(":{minute:02}") };
    format!("{twelve}{mm} {}", if hour < 12 { "AM" } else { "PM" })
}

/// One to three times, no repeats, at least three hours apart counting across midnight; sorted.
fn checked_times(times: &[String]) -> Result<Vec<String>, String> {
    if times.is_empty() {
        return Err("Choose at least one update time.".to_string());
    }
    if times.len() > MOST_TIMES {
        return Err("Knowlu updates at most three times a day.".to_string());
    }
    let mut clock: Vec<(i32, &str)> = Vec::new();
    for t in times {
        let minutes = strict_minutes(t)
            .ok_or_else(|| format!("\"{t}\" is not a time. Write it as HH:MM, from 00:00 to 23:59."))?;
        if clock.iter().any(|(seen, _)| *seen == minutes) {
            return Err(format!("{} is there twice.", said(minutes)));
        }
        clock.push((minutes, t));
    }
    clock.sort();
    let too_close = |a: i32, b: i32| format!("{} and {} are less than three hours apart.", said(a), said(b));
    for pair in clock.windows(2) {
        if pair[1].0 - pair[0].0 < LEAST_GAP_MINUTES {
            return Err(too_close(pair[0].0, pair[1].0));
        }
    }
    if let (Some(first), Some(last)) = (clock.first(), clock.last()) {
        if clock.len() > 1 && first.0 + 24 * 60 - last.0 < LEAST_GAP_MINUTES {
            return Err(too_close(last.0, first.0));
        }
    }
    Ok(clock.into_iter().map(|(_, t)| t.to_string()).collect())
}

fn unquote(value: &str) -> &str {
    let v = value.trim();
    for q in ['\'', '"'] {
        if v.len() >= 2 && v.starts_with(q) && v.ends_with(q) {
            return &v[1..v.len() - 1];
        }
    }
    v
}

/// The `local` runner's `times:` line in `text`: the byte range of the line without its ending,
/// and everything before `times:` on it. `None` when there is no `local` entry or its times are
/// not on one bracketed line. The finder is deliberately plain; the parse check in
/// [`set_local_times`] refuses any edit it gets wrong.
fn local_times_line(text: &str) -> Option<(usize, usize, String)> {
    struct Entry {
        name: Option<String>,
        times: Option<(usize, usize, String, String)>,
    }
    let mut entries: Vec<Entry> = Vec::new();
    let mut in_runners = false;
    let mut dash_indent: Option<usize> = None;
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        let start = offset;
        offset += raw.len();
        let body = raw.strip_suffix('\n').unwrap_or(raw);
        let body = body.strip_suffix('\r').unwrap_or(body);
        let trimmed = body.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = body.len() - trimmed.len();
        if indent == 0 {
            in_runners = trimmed.starts_with("runners:");
            continue;
        }
        if !in_runners {
            continue;
        }
        let mut key = trimmed;
        if trimmed == "-" || trimmed.starts_with("- ") {
            let first = *dash_indent.get_or_insert(indent);
            if indent == first {
                entries.push(Entry { name: None, times: None });
                key = trimmed[1..].trim_start();
            }
        }
        let Some(entry) = entries.last_mut() else { continue };
        if let Some(rest) = key.strip_prefix("name:") {
            entry.name.get_or_insert_with(|| unquote(rest).to_string());
        } else if let Some(rest) = key.strip_prefix("times:") {
            if entry.times.is_none() {
                let prefix = body[..body.len() - key.len()].to_string();
                entry.times = Some((start, start + body.len(), prefix, rest.trim().to_string()));
            }
        }
    }
    let local = entries.into_iter().find(|e| e.name.as_deref() == Some("local"))?;
    let (start, end, prefix, value) = local.times?;
    (value.starts_with('[') && value.ends_with(']')).then_some((start, end, prefix))
}

/// `local`'s times as YAML values, every entry named `local` in `doc` set to `times`.
fn with_local_times(mut doc: serde_yaml_ng::Value, times: &[String]) -> serde_yaml_ng::Value {
    if let Some(entries) = doc.get_mut("runners").and_then(|r| r.as_sequence_mut()) {
        for entry in entries {
            if entry.get("name").and_then(|n| n.as_str()) == Some("local") {
                if let Some(map) = entry.as_mapping_mut() {
                    let list = times.iter().map(|t| serde_yaml_ng::Value::String(t.clone())).collect();
                    map.insert(serde_yaml_ng::Value::String("times".to_string()), serde_yaml_ng::Value::Sequence(list));
                }
            }
        }
    }
    doc
}

/// The parse check: `candidate` read as the scheduler reads it gives `local` exactly `times`, and
/// differs from `current` in nothing else.
fn only_the_times_changed(current: &Path, candidate: &Path, times: &[String]) -> bool {
    let (Ok(before), Ok(after)) = (load_runners_config(current), load_runners_config(candidate)) else {
        return false;
    };
    let runners_ok = before.len() == after.len()
        && before.iter().zip(&after).all(|(old, new)| {
            if old.name == "local" {
                *new == RunnerConfig { times: times.to_vec(), ..old.clone() }
            } else {
                old == new
            }
        });
    let doc = |path: &Path| {
        crate::pystr::read_text(path)
            .ok()
            .and_then(|text| serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&text).ok())
    };
    match (doc(current), doc(candidate)) {
        (Some(old), Some(new)) => runners_ok && with_local_times(old, times) == new,
        _ => false,
    }
}

/// `bytes` to `<path>.tmp<pid>` beside `path`; the temp path.
fn write_beside(path: &Path, bytes: &[u8]) -> Result<std::path::PathBuf, String> {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", tmp.display())
    })?;
    Ok(tmp)
}

fn rename_over(tmp: &Path, path: &Path) -> Result<(), String> {
    std::fs::rename(tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        format!("{}: {e}", path.display())
    })
}

/// Save the `local` runner's update times (F-23). Only the `times:` line of `config/runners.yaml`
/// changes, in the wizard's shape (`scaffold::runners_yaml`), keeping its own line ending and
/// every other byte; the file's raw bytes are edited, never `pystr::read_text`/`write_text`,
/// which would rewrite every line's ending.
///
/// First `state/schedule-changed.json` gets `local`'s `at` (now) and `was` (the times on the list
/// without a break since before any save in the last 24 hours), then the settings file; each is written beside and renamed over, because the scheduler
/// re-reads the file every tick and a half-written one reads as no runners. No journal record:
/// the file is not a note. A refusal names its reason and writes nothing.
pub fn set_local_times(vault: &Path, times: &[String], now: Option<Timestamp>) -> Result<(), String> {
    let times = checked_times(times)?;
    let path = vault.join("config").join("runners.yaml");
    let raw = match std::fs::read(&path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(HAND_EDITED.to_string()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let text = String::from_utf8(raw).map_err(|_| HAND_EDITED.to_string())?;
    let was = load_runners_config(&path)?
        .into_iter()
        .find(|r| r.name == "local")
        .ok_or_else(|| HAND_EDITED.to_string())?
        .times;
    let (start, end, prefix) = local_times_line(&text).ok_or_else(|| HAND_EDITED.to_string())?;
    let quoted: Vec<String> = times.iter().map(|t| format!("'{t}'")).collect();
    let edited = format!("{}{prefix}times: [{}]{}", &text[..start], quoted.join(", "), &text[end..]);

    let tmp = write_beside(&path, edited.as_bytes())?;
    if !only_the_times_changed(&path, &tmp, &times) {
        let _ = std::fs::remove_file(&tmp);
        return Err(CHANGES_MORE.to_string());
    }
    let at = now.unwrap_or_else(Timestamp::now);
    let was = kept_since_last_save(vault, &was, at);
    if let Err(e) = write_marker(vault, &now_ts(Some(at)), &was) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    rename_over(&tmp, &path)
}

/// The list this save replaces, less any time a save in the last 24 hours added: a time counts as
/// kept only if it has been on the list without a break since before that save. An older entry
/// affects no due time [`expected_status`] can still read.
fn kept_since_last_save(vault: &Path, before: &[String], now: Timestamp) -> Vec<String> {
    match schedule_changes(vault).remove("local") {
        Some(prev) if now.duration_since(prev.at) < SignedDuration::from_hours(24) => before
            .iter()
            .filter(|t| runner_clock(t).is_some_and(|c| prev.was.contains(&c)))
            .cloned()
            .collect(),
        _ => before.to_vec(),
    }
}

/// `state/schedule-changed.json` with `local` set; other runners' keys are kept.
fn write_marker(vault: &Path, at: &str, was: &[String]) -> Result<(), String> {
    let state = vault.join("state");
    let path = state.join(SCHEDULE_CHANGED);
    let mut map = match std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        Some(Value::Object(map)) => map,
        _ => serde_json::Map::new(),
    };
    map.insert("local".to_string(), serde_json::json!({"at": at, "was": was}));
    std::fs::create_dir_all(&state).map_err(|e| format!("{}: {e}", state.display()))?;
    let bytes = format!("{}\n", crate::ledger::dumps_value(&Value::Object(map)));
    let tmp = write_beside(&path, bytes.as_bytes())?;
    rename_over(&tmp, &path)
}

/// A runner time's hour and minute, read as [`due_times`] reads them.
fn runner_clock(hhmm: &str) -> Option<(i8, i8)> {
    let parts: Vec<&str> = hhmm.split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    Some((parts[0].trim().parse().ok()?, parts[1].trim().parse().ok()?))
}

struct ScheduleChange {
    at: Timestamp,
    was: Vec<(i8, i8)>,
}

/// The marker's readable entries. A missing, unreadable or non-object file, and an entry with no
/// readable `at` or no `was` list, give nothing.
fn schedule_changes(vault: &Path) -> std::collections::BTreeMap<String, ScheduleChange> {
    let mut out = std::collections::BTreeMap::new();
    let Some(Value::Object(map)) = std::fs::read_to_string(vault.join("state").join(SCHEDULE_CHANGED))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return out;
    };
    for (runner, entry) in map {
        let at = entry.get("at").and_then(Value::as_str).and_then(parse_ts);
        let was = entry.get("was").and_then(Value::as_array);
        if let (Some(at), Some(was)) = (at, was) {
            let was = was.iter().filter_map(Value::as_str).filter_map(runner_clock).collect();
            out.insert(runner, ScheduleChange { at, was });
        }
    }
    out
}

/// Every scheduled time for one runner that fell inside the last 24 hours, in order.
///
/// Both yesterday's and today's *local* dates are walked, because a runner scheduled at 18:00
/// local has a due time within the last 24 hours that belongs to yesterday's date whenever the
/// clock is earlier than 18:00 now.
fn due_times(
    times: &[String],
    tz: &TimeZone,
    now: Timestamp,
) -> Result<Vec<Timestamp>, String> {
    let local_now = now.to_zoned(tz.clone());
    let day_ago = now
        .checked_sub(SignedDuration::from_hours(24))
        .map_err(|err| err.to_string())?;
    let mut dues: Vec<Timestamp> = Vec::new();
    for offset in [1i64, 0] {
        // `local_now - timedelta(days=offset)` then `.date()`: an absolute 24-hour shift on an
        // aware datetime, so `SignedDuration`, not a calendar span.
        let shifted = local_now
            .checked_sub(SignedDuration::from_hours(24 * offset))
            .map_err(|err| err.to_string())?;
        let day = shifted.date();
        for hhmm in times {
            let parts: Vec<&str> = hhmm.split(':').collect();
            if parts.len() != 2 {
                return Err(format!("bad runner time {hhmm:?}"));
            }
            let hour: i8 = parts[0]
                .trim()
                .parse()
                .map_err(|_| format!("bad runner time {hhmm:?}"))?;
            let minute: i8 = parts[1]
                .trim()
                .parse()
                .map_err(|_| format!("bad runner time {hhmm:?}"))?;
            let time = jiff::civil::Time::new(hour, minute, 0, 0)
                .map_err(|_| format!("bad runner time {hhmm:?}"))?;
            let due = day
                .to_datetime(time)
                .to_zoned(tz.clone())
                .map_err(|err| err.to_string())?
                .timestamp();
            if day_ago <= due && due <= now {
                dues.push(due);
            }
        }
    }
    dues.sort();
    Ok(dues)
}

fn parse_ts(text: &str) -> Option<Timestamp> {
    text.parse::<Timestamp>().ok()
}

/// For each runner and each due time in the last 24h: `seen` | `late` | `missing` | `crashed`.
///
/// **The 2026-08-26 lesson, encoded.** A `start` without an `end` past grace is *crashed*; no
/// `start` at all past grace is *missing*; inside the grace window it is *late* — and a late run
/// must not be acted on. On that date the scheduler fired 31 minutes late, `list_runs` showed
/// nothing, and the run began 89 seconds after the check that concluded it was dead. Acting on
/// that read fired a duplicate run onto a day whose approval budget was already spent.
///
/// Python opens with `if now.tzinfo is None: now = now.replace(tzinfo=utc)`. That branch is
/// structurally unreachable here — a `Timestamp` is always an absolute instant.
///
/// A `start` record whose `ts` will not parse is skipped, where Python raises. Only a corrupt
/// ledger reaches it, and a monitoring call that dies is worse than one that under-counts.
pub fn expected_status(vault: &Path, now: Timestamp) -> Result<Vec<StatusRow>, String> {
    let config = load_runners_config(&vault.join("config").join("runners.yaml"))?;
    let since = now
        .checked_sub(SignedDuration::from_hours(26))
        .map_err(|err| err.to_string())?
        .to_zoned(TimeZone::UTC)
        .strftime("%Y-%m-%d")
        .to_string();
    let records = Runs::new(vault).read(Some(&since));
    let starts: Vec<&Record> =
        records.iter().filter(|r| str_field(r, "phase") == "start").collect();
    let ends: std::collections::BTreeSet<String> = records
        .iter()
        .filter(|r| str_field(r, "phase") == "end")
        .map(|r| str_field(r, "run_id"))
        .collect();

    let changes = schedule_changes(vault);

    let mut out: Vec<StatusRow> = Vec::new();
    for runner in &config {
        let tz = TimeZone::get(&runner.tz)
            .map_err(|_| format!("unknown time zone {:?} for runner {}", runner.tz, runner.name))?;
        let grace = SignedDuration::from_mins(runner.grace_minutes);
        // F-23: a due time before the save is dropped when its time was not on the old list; a
        // kept time is judged as any day's, so its real miss still reads "missing".
        let dues = match changes.get(&runner.name) {
            None => due_times(&runner.times, &tz, now)?,
            Some(change) => {
                let mut dues = Vec::new();
                for hhmm in &runner.times {
                    let kept = runner_clock(hhmm).is_some_and(|c| change.was.contains(&c));
                    for due in due_times(std::slice::from_ref(hhmm), &tz, now)? {
                        if kept || due >= change.at {
                            dues.push(due);
                        }
                    }
                }
                dues.sort();
                dues
            }
        };
        for due in dues {
            let window_start = due
                .checked_sub(SignedDuration::from_mins(5))
                .map_err(|err| err.to_string())?;
            let window_end = due.checked_add(grace).map_err(|err| err.to_string())?;
            let hits: Vec<&&Record> = starts
                .iter()
                .filter(|s| {
                    str_field(s, "runner") == runner.name
                        && match parse_ts(&str_field(s, "ts")) {
                            Some(ts) => window_start <= ts && ts <= window_end,
                            None => false,
                        }
                })
                .collect();
            let status = if let Some(last) = hits.last() {
                if hits.iter().any(|h| ends.contains(&str_field(h, "run_id"))) {
                    "seen"
                } else {
                    let started = parse_ts(&str_field(last, "ts")).unwrap_or(due);
                    let deadline = started.checked_add(grace).unwrap_or(window_end);
                    if now > deadline {
                        "crashed"
                    } else {
                        "late"
                    }
                }
            } else if now <= window_end {
                "late"
            } else {
                "missing"
            };
            out.push(StatusRow {
                runner: runner.name.clone(),
                due: due
                    .to_zoned(TimeZone::UTC)
                    .strftime("%Y-%m-%dT%H:%M:%SZ")
                    .to_string(),
                status,
            });
        }
    }
    Ok(out)
}

/// How far back [`source_reads`] looks. A source with no good read inside it has none.
pub const SOURCE_READ_DAYS: i64 = 14;

/// One source the vault's config names, and when it was last read (v0.4.3 note D4, F-17).
///
/// `kind` is `coursework` (`id` is its run step's name, `zybooks` or `vhl`), `calendar` (`id` is
/// the feed's `name`) or `lms` (`id` is `lms`). `last_read` is the `ts` of the newest run `end`
/// record in the last [`SOURCE_READ_DAYS`] days that read it, or `None`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SourceRead {
    pub kind: &'static str,
    pub id: String,
    pub last_read: Option<String>,
}

/// [`source_reads_at`] now.
pub fn source_reads(vault: &Path) -> Vec<SourceRead> {
    source_reads_at(vault, Timestamp::now())
}

/// Every source `config/ingest.yaml` names, with its last read from the run records. Pure: it
/// reads the config and a bounded slice of `state/runs/`, and writes nothing.
///
/// - **zyBooks, VHL** when `coursework.<name>.enabled`: the newest `coursework` run whose step of
///   that name is ok and either the run ended ok or the step's `items` is above 0. A run that fails
///   as a whole leaves both steps ok with no items, and that is not a read.
/// - **Each calendar feed with an address** (`cloud:` markers included): the newest `local` (rank)
///   run with a `calendar` step none of whose lines starts `{name}: fetch failed` or
///   `{name}: no ics_url`. Any other line about the feed (a skipped event) came from a feed that
///   was read.
/// - **The LMS feed** when the config has an `ics_url` or the window holds an `ingest` run record:
///   the newest `ingest` run whose `lms` step is ok.
pub fn source_reads_at(vault: &Path, now: Timestamp) -> Vec<SourceRead> {
    let config = crate::coursework::load_coursework_config(vault)
        .map(|(config, _)| config)
        .unwrap_or_default();
    let since = now
        .checked_sub(SignedDuration::from_hours(24 * SOURCE_READ_DAYS))
        .map(|since| now_ts(Some(since)))
        .ok();
    let records = Runs::new(vault).read(since.as_deref());
    let ends: Vec<&Record> = records
        .iter()
        .filter(|r| str_field(r, "phase") == "end")
        .filter(|r| since.as_deref().is_none_or(|s| str_field(r, "ts").as_str() >= s))
        .collect();
    let steps_of = |end: &Record, name: &str| -> Vec<Record> {
        match end.get("steps") {
            Some(Value::Array(steps)) => steps
                .iter()
                .filter_map(|s| s.as_object())
                .filter(|s| str_field(s, "name") == name)
                .cloned()
                .collect(),
            _ => Vec::new(),
        }
    };
    let newest = |runner: &str, read: &dyn Fn(&Record) -> bool| -> Option<String> {
        ends.iter()
            .filter(|end| str_field(end, "runner") == runner && read(end))
            .map(|end| str_field(end, "ts"))
            .max()
    };

    let mut out = Vec::new();
    let block = match crate::yaml::get(&config, "coursework") {
        Some(serde_yaml_ng::Value::Mapping(map)) => map.clone(),
        _ => serde_yaml_ng::Mapping::new(),
    };
    for name in ["zybooks", "vhl"] {
        let enabled = match crate::yaml::get(&block, name) {
            Some(serde_yaml_ng::Value::Mapping(cfg)) => {
                crate::yaml::get(cfg, "enabled").map(crate::pystr::yaml_truthy).unwrap_or(false)
            }
            _ => false,
        };
        if !enabled {
            continue;
        }
        let read = |end: &Record| {
            let run_ok = str_field(end, "result") == "ok";
            steps_of(end, name).iter().any(|step| {
                let items = step.get("counts").and_then(|c| c.get("items")).and_then(Value::as_i64).unwrap_or(0);
                str_field(step, "result") == "ok" && (run_ok || items > 0)
            })
        };
        out.push(SourceRead { kind: "coursework", id: name.to_string(), last_read: newest("coursework", &read) });
    }
    for (name, url) in crate::calfeed::calendar_entries(vault) {
        if url.is_empty() {
            continue;
        }
        let failed = [format!("{name}: fetch failed"), format!("{name}: no ics_url")];
        let read = |end: &Record| {
            let steps = steps_of(end, "calendar");
            !steps.is_empty()
                && steps.iter().all(|step| {
                    str_field(step, "message")
                        .split('\n')
                        .all(|line| !failed.iter().any(|f| line.starts_with(f.as_str())))
                })
        };
        out.push(SourceRead { kind: "calendar", id: name, last_read: newest("local", &read) });
    }
    let has_address = crate::yaml::get(&config, "ics_url")
        .and_then(crate::yaml::text)
        .is_some_and(|url| !crate::pystr::strip(&url).is_empty());
    let has_record = records.iter().any(|r| str_field(r, "runner") == "ingest");
    if has_address || has_record {
        let read = |end: &Record| steps_of(end, "lms").iter().any(|step| str_field(step, "result") == "ok");
        out.push(SourceRead { kind: "lms", id: "lms".to_string(), last_read: newest("ingest", &read) });
    }
    out
}

/// `--counts name=int` — the shape `engine.runs step` accepts on the command line.
///
/// Python calls `parser.error()`, which exits 2. Here the caller decides; the message is the same.
pub fn parse_counts(pairs: &[String]) -> Result<Vec<(String, i64)>, String> {
    let mut counts = Vec::new();
    for pair in pairs {
        let (key, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("--counts expects name=int, got '{pair}'"))?;
        let parsed: i64 = value
            .parse()
            .map_err(|_| format!("--counts expects name=int, got '{pair}'"))?;
        counts.push((key.to_string(), parsed));
    }
    Ok(counts)
}

/// `f"- {when:%Y-%m-%d %H:%M} {runner} {result} {summary}"`, with the summary flattened.
///
/// The flattening is Python's `" ".join(str(x).split())`: a bare `split()` breaks on *runs* of
/// whitespace and strips the ends, so every newline, tab and repeated space collapses to one
/// space. [`pystr::is_python_space`] is the predicate rather than Rust's `char::is_whitespace`
/// because Python's `str.split()` also breaks on `\x1c`–`\x1f`, which Unicode does not call
/// whitespace.
///
/// A missing `runner` or `result` renders as an empty field where Python raises `KeyError`. No
/// caller can produce that — both are written by `end_run` — and raising here would cost a run
/// the only durable diagnostic it has.
pub fn log_line(end_record: &serde_json::Value, when: DateTime) -> String {
    let field = |key: &str| -> String {
        end_record
            .get(key)
            .map(pystr::json_str)
            .unwrap_or_else(String::new)
    };
    let raw_summary = end_record
        .get("summary")
        .map(pystr::json_str)
        .unwrap_or_default();
    let summary = raw_summary
        .split(pystr::is_python_space)
        .filter(|part| !part.is_empty())
        .collect::<Vec<&str>>()
        .join(" ");
    format!(
        "- {} {} {} {}",
        when.strftime("%Y-%m-%d %H:%M"),
        field("runner"),
        field("result"),
        summary
    )
}

#[cfg(test)]
mod tests {
    //! `tests/test_runs.py`, ported.

    use jiff::civil::date;

    use super::*;

    // --- the rest of tests/test_runs.py (plan Task 14) ---------------------------------------
    //
    // Python's tests monkeypatch `KNOWLU_DEVICE`. Rust tests share one process and run in
    // parallel, so setting a process-wide env var here would leak into every other test that
    // reads `device_name()`. `start_run` already takes a `device` override — that is what the
    // device assertion uses; the `step` and `end` records are checked against `device_name()`
    // itself, which is the same value Python's monkeypatch was standing in for — and the test
    // that does so holds `journal::DEVICE_ENV_MUTEX` for the whole span, since a test that sets
    // `KNOWLU_DEVICE` (`history.rs`'s did, until C3′ removed it) could otherwise be observed here.

    use std::path::PathBuf;

    use jiff::civil::date as civil_date;

    const CFG: &str = concat!(
        "runners:\n",
        "  - name: cloud\n",
        "    times: [\"13:00\", \"20:00\"]\n",
        "    tz: UTC\n",
        "    grace_minutes: 45\n",
        "  - name: local\n",
        "    times: [\"12:00\", \"18:00\"]\n",
        "    tz: America/Chicago\n",
        "    grace_minutes: 20\n",
    );

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "qo-runs-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn make_vault(name: &str) -> PathBuf {
        let vault = scratch(name);
        std::fs::create_dir_all(vault.join("config")).unwrap();
        pystr::write_text(&vault.join("config").join("runners.yaml"), CFG).unwrap();
        vault
    }

    /// Every record in `state/runs/`, in file order.
    fn records(vault: &Path) -> Vec<serde_json::Value> {
        let dir = vault.join("state").join("runs");
        let mut files: Vec<PathBuf> = match std::fs::read_dir(&dir) {
            Ok(entries) => entries.flatten().map(|e| e.path()).collect(),
            Err(_) => return Vec::new(),
        };
        files.sort();
        let mut out = Vec::new();
        for file in files {
            let text = pystr::read_text(&file).unwrap_or_default();
            for line in pystr::splitlines(&text) {
                if !pystr::strip(line).is_empty() {
                    out.push(serde_json::from_str(line).expect("every run record is valid JSON"));
                }
            }
        }
        out
    }

    fn at(hour: i8, minute: i8, second: i8) -> Timestamp {
        civil_date(2026, 8, 29)
            .at(hour, minute, second, 0)
            .to_zoned(TimeZone::UTC)
            .unwrap()
            .timestamp()
    }

    #[test]
    fn start_step_end_records_full_text_and_fold_steps() {
        // `add_step` below reads the process-global `device_name()` internally (no override is
        // passed), and the assertion further down compares against it — so this test holds
        // `journal::DEVICE_ENV_MUTEX` across both, the same lock every `KNOWLU_DEVICE` setter
        // takes, rather than racing any test that is mid-`set_var`/`remove_var` on `KNOWLU_DEVICE`.
        let _guard = crate::journal::DEVICE_ENV_MUTEX.lock().unwrap();
        let vault = make_vault("startstepend");
        let t0 = at(17, 0, 3);
        let run_id = start_run(&vault, "local", Some(t0), Some("desktop"), Some("a7994ca"));
        assert_eq!(run_id, "local-2026-08-29T17:00:03Z");
        // Captured once, while the lock is held, and reused below instead of calling
        // `device_name()` a second time at the assertion.
        let expected_device = crate::journal::device_name();
        add_step(
            &vault,
            &run_id,
            "coursework",
            "ok",
            &[("created", 0), ("updated", 1)],
            "",
            Some(t0),
        );
        // **Never truncated (F11).** The whole point of the run record is that the run-log line is
        // a summary of something that still holds the full text.
        let long_warning = format!("blount: not an ICS response — {}", "x".repeat(500));
        let extra: Record = serde_json::from_value(serde_json::json!({
            "name": "events", "result": "WARN", "counts": {}, "message": long_warning
        }))
        .unwrap();
        let end = end_run(
            &vault,
            &run_id,
            "WARN",
            "today.md refreshed (133 active)",
            3,
            Some(at(17, 0, 41)),
            Some("b1c2d3e"),
            &[extra],
            None,
        );

        let recs = records(&vault);
        let phases: Vec<&str> = recs.iter().map(|r| r["phase"].as_str().unwrap()).collect();
        assert_eq!(phases, vec!["start", "step", "end"]);
        assert_eq!(recs[0]["runner"], serde_json::json!("local"));
        assert_eq!(recs[0]["device"], serde_json::json!("desktop"));
        assert_eq!(recs[0]["git_before"], serde_json::json!("a7994ca"));
        assert_eq!(recs[1]["device"], serde_json::json!(expected_device));

        assert_eq!(end["result"], serde_json::json!("WARN"));
        assert_eq!(end["git_after"], serde_json::json!("b1c2d3e"));
        assert_eq!(end["journal_records"], serde_json::json!(3));
        let names: Vec<&str> = end["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, vec!["coursework", "events"]);
        assert_eq!(end["steps"][1]["message"], serde_json::json!(long_warning));
        assert_eq!(
            end["summary"],
            serde_json::json!("today.md refreshed (133 active)")
        );
        // `runner` was not supplied, so it comes from splitting the id on "-20".
        assert_eq!(end["runner"], serde_json::json!("local"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn end_run_tolerates_an_unparseable_day_in_run_id() {
        // The regex matches `2026-13-45`; the date parse then fails and `since` falls back to
        // reading everything, rather than the whole call failing.
        let vault = make_vault("badday");
        start_run(&vault, "cloud", Some(at(13, 0, 0)), None, None);
        let end = end_run(
            &vault,
            "cloud-2026-13-45T00:00:00Z",
            "ok",
            "x",
            0,
            None,
            None,
            &[],
            None,
        );
        assert_eq!(end["run_id"], serde_json::json!("cloud-2026-13-45T00:00:00Z"));
        assert_eq!(end["phase"], serde_json::json!("end"));
        assert_eq!(end["result"], serde_json::json!("ok"));
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn load_runners_config_defaults() {
        let vault = make_vault("cfg");
        let cfg = load_runners_config(&vault.join("config").join("runners.yaml")).unwrap();
        assert_eq!(cfg[0].name, "cloud");
        assert_eq!(cfg[0].grace_minutes, 45);
        assert_eq!(cfg[0].times, vec!["13:00", "20:00"]);
        assert_eq!(cfg[1].tz, "America/Chicago");
        assert_eq!(cfg[1].grace_minutes, 20);
        assert_eq!(
            load_runners_config(&vault.join("missing.yaml")).unwrap(),
            Vec::new()
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn a_runner_with_no_tz_defaults_to_utc_and_no_grace_to_thirty() {
        let vault = scratch("cfgdefaults");
        std::fs::create_dir_all(vault.join("config")).unwrap();
        pystr::write_text(
            &vault.join("config").join("runners.yaml"),
            "runners:\n  - name: bare\n",
        )
        .unwrap();
        let cfg = load_runners_config(&vault.join("config").join("runners.yaml")).unwrap();
        assert_eq!(
            cfg,
            vec![RunnerConfig {
                name: "bare".to_string(),
                times: Vec::new(),
                tz: "UTC".to_string(),
                grace_minutes: 30,
            }]
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn a_runner_entry_with_an_extra_key_is_read_as_python_reads_it() {
        // The cutover plan (Task 1) puts `device:` under the `local` entry so local-run.ps1 can
        // refuse to run on any machine but the designated one. Neither engine reads it: Python's
        // `load_runners_config` picks the four fields it knows and ignores the rest (measured
        // 2026-09-02), and this pins the port to the same shape so the key can never become a
        // parse failure in one engine and not the other.
        let vault = scratch("cfgextrakey");
        std::fs::create_dir_all(vault.join("config")).unwrap();
        pystr::write_text(
            &vault.join("config").join("runners.yaml"),
            "runners:\n  - name: local\n    times: [\"12:00\", \"18:00\"]\n    tz: America/Chicago\n    grace_minutes: 20\n    device: SOME-MACHINE\n",
        )
        .unwrap();
        let cfg = load_runners_config(&vault.join("config").join("runners.yaml")).unwrap();
        assert_eq!(
            cfg,
            vec![RunnerConfig {
                name: "local".to_string(),
                times: vec!["12:00".to_string(), "18:00".to_string()],
                tz: "America/Chicago".to_string(),
                grace_minutes: 20,
            }]
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn a_runner_entry_with_no_name_is_a_loud_failure_not_a_silent_drop() {
        // Python raises KeyError here and does not catch it. Dropping the runner instead would
        // make the one file whose job is noticing a runner that did not fire quietly monitor one
        // fewer runner.
        let vault = scratch("cfgnoname");
        std::fs::create_dir_all(vault.join("config")).unwrap();
        pystr::write_text(
            &vault.join("config").join("runners.yaml"),
            "runners:\n  - times: [\"13:00\"]\n",
        )
        .unwrap();
        assert!(load_runners_config(&vault.join("config").join("runners.yaml")).is_err());
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn expected_status_seen_late_missing_crashed() {
        let vault = make_vault("status");
        // cloud due 13:00Z: a run started 13:31 and ended -> seen. Late but fine; that is the
        // 2026-08-26 lesson, where a 31-minute-late run looked identical to a dead one.
        let rid = start_run(&vault, "cloud", Some(at(13, 31, 48)), None, None);
        end_run(&vault, &rid, "ok", "x", 0, Some(at(13, 40, 0)), None, &[], None);
        // local due 12:00 CT (17:00Z): started, never ended -> crashed once past grace.
        start_run(&vault, "local", Some(at(17, 0, 3)), None, None);

        // cloud's 20:00Z is due and inside its 45-minute grace.
        let now = at(20, 10, 0);
        let rows = expected_status(&vault, now).unwrap();
        let status = |runner: &str, due: &str| -> &'static str {
            rows.iter()
                .find(|r| r.runner == runner && r.due == due)
                .unwrap_or_else(|| panic!("no row for {runner} {due}\n{rows:#?}"))
                .status
        };
        assert_eq!(status("cloud", "2026-08-29T13:00:00Z"), "seen");
        assert_eq!(status("cloud", "2026-08-29T20:00:00Z"), "late");
        assert_eq!(status("local", "2026-08-29T17:00:00Z"), "crashed");
        // yesterday's 18:00 CT, never ran
        assert_eq!(status("local", "2026-08-28T23:00:00Z"), "missing");
        assert_eq!(rows.len(), 4, "{rows:#?}");
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn a_run_still_inside_its_grace_window_is_late_not_crashed() {
        // The distinction that matters: acting on a "late" run is what fired a duplicate onto a
        // day whose approval budget was already spent.
        let vault = make_vault("grace");
        start_run(&vault, "cloud", Some(at(13, 5, 0)), None, None);
        let rows = expected_status(&vault, at(13, 30, 0)).unwrap();
        let row = rows
            .iter()
            .find(|r| r.runner == "cloud" && r.due == "2026-08-29T13:00:00Z")
            .unwrap();
        assert_eq!(row.status, "late");
        // …and crashed once the grace window has passed.
        let rows = expected_status(&vault, at(14, 30, 0)).unwrap();
        let row = rows
            .iter()
            .find(|r| r.runner == "cloud" && r.due == "2026-08-29T13:00:00Z")
            .unwrap();
        assert_eq!(row.status, "crashed");
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn malformed_runners_yaml_degrades_to_empty() {
        let vault = scratch("badyaml");
        std::fs::create_dir_all(vault.join("config")).unwrap();
        pystr::write_text(
            &vault.join("config").join("runners.yaml"),
            "runners: [unclosed\n",
        )
        .unwrap();
        assert_eq!(
            load_runners_config(&vault.join("config").join("runners.yaml")).unwrap(),
            Vec::new()
        );
        assert_eq!(expected_status(&vault, at(20, 10, 0)).unwrap(), Vec::new());
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn step_rejects_non_int_counts_and_records_valid_ones() {
        let vault = make_vault("clistep");
        let run_id = start_run(&vault, "cloud", Some(at(13, 0, 0)), None, None);
        assert!(parse_counts(&["created=three".to_string()]).is_err());
        assert!(parse_counts(&["created".to_string()]).is_err());
        let counts = parse_counts(&["created=2".to_string(), "proposed=1".to_string()]).unwrap();
        let pairs: Vec<(&str, i64)> =
            counts.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        add_step(&vault, &run_id, "gmail", "ok", &pairs, "", None);

        let bare: Record = serde_json::from_value(serde_json::json!({
            "name": "bare", "result": "ok"
        }))
        .unwrap();
        let end = end_run(
            &vault,
            &run_id,
            "ok",
            "x",
            0,
            Some(at(13, 5, 0)),
            None,
            &[bare],
            None,
        );
        assert_eq!(
            end["steps"][0]["counts"],
            serde_json::json!({"created": 2, "proposed": 1})
        );
        // A step handed in bare comes back with every key filled.
        assert_eq!(
            end["steps"][1],
            serde_json::json!({"name": "bare", "result": "ok", "counts": {}, "message": ""})
        );
        assert!(records(&vault).iter().all(|r| r["seq"].is_i64()));
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// The artefact oracle for `state/runs/`: four records, exactly as **Python** writes them.
    ///
    /// `tests/fixtures/run-records-reference.json` was produced by calling the Python
    /// `engine.runs` through `start_run` / `add_step` / `end_run` at pinned timestamps. It is a
    /// **frozen reference**: if this fails, the Rust engine is wrong. Do not regenerate it.
    ///
    /// Two fields are dropped from both sides before comparing, and only two: `seq`, which is a
    /// *process* counter and so depends on how many records this process has already written, and
    /// `device`, which is the machine's name. Both are pinned by unit tests above instead; leaving
    /// them in would make the reference unportable rather than stronger.
    ///
    /// What it does pin: the run-id shape, the millisecond timestamp spelling, `git_before` /
    /// `git_after`, the folded step list in order, an **untruncated** multi-line message, the
    /// filled-in defaults on a bare step, and `journal_records`.
    #[test]
    fn the_run_records_match_python_byte_for_byte() {
        let vault = make_vault("oracle");
        let t0 = at(17, 0, 3);
        let run_id = start_run(&vault, "local", Some(t0), Some("desktop"), Some("a7994ca"));
        add_step(
            &vault,
            &run_id,
            "coursework",
            "ok",
            &[("created", 0), ("updated", 1)],
            "",
            Some(t0),
        );
        add_step(
            &vault,
            &run_id,
            "events",
            "WARN",
            &[],
            "blount: not an ICS response\nsecond line",
            Some(at(17, 0, 12)),
        );
        let bare: Record =
            serde_json::from_value(serde_json::json!({"name": "bare", "result": "ok"})).unwrap();
        end_run(
            &vault,
            &run_id,
            "WARN",
            "today.md refreshed (133 active)",
            3,
            Some(at(17, 0, 41)),
            Some("b1c2d3e"),
            &[bare],
            Some("local"),
        );

        let rows: Vec<serde_json::Value> = records(&vault)
            .into_iter()
            .map(|mut record| {
                if let Some(map) = record.as_object_mut() {
                    map.remove("seq");
                    map.remove("device");
                }
                record
            })
            .collect();
        let rendered = crate::ledger::dumps_value(&serde_json::Value::Array(rows));
        let expected = std::fs::read_to_string("tests/fixtures/run-records-reference.json")
            .expect("the frozen Python reference is committed");
        assert_eq!(
            rendered, expected,
            "the Rust run records diverged from Python. The reference is frozen: fix the engine, \
             do not regenerate tests/fixtures/run-records-reference.json."
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    #[test]
    fn git_sha_reads_this_repo_and_never_propagates() {
        // The repo the tests run in is a git checkout, so this exercises the success path.
        let here = git_sha(Path::new("."));
        assert!(here.is_some(), "cargo test runs from the repo root");
        let sha = here.unwrap();
        assert!(
            sha.len() >= 7 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "{sha:?}"
        );
        // Not a repository: git exits non-zero, and every failure is None rather than a raise.
        let outside = scratch("nogit");
        std::fs::create_dir_all(&outside).unwrap();
        assert_eq!(git_sha(&outside), None);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn due_times_walks_yesterday_and_today_and_keeps_only_the_last_24_hours() {
        let tz = TimeZone::get("America/Chicago").unwrap();
        let times = vec!["12:00".to_string(), "18:00".to_string()];
        let dues = due_times(&times, &tz, at(20, 10, 0)).unwrap();
        let rendered: Vec<String> = dues
            .iter()
            .map(|d| {
                d.to_zoned(TimeZone::UTC)
                    .strftime("%Y-%m-%dT%H:%M:%SZ")
                    .to_string()
            })
            .collect();
        // 08-28 18:00 CT and 08-29 12:00 CT are inside the window; 08-28 12:00 CT is 27 hours ago
        // and 08-29 18:00 CT has not happened yet.
        assert_eq!(
            rendered,
            vec!["2026-08-28T23:00:00Z", "2026-08-29T17:00:00Z"]
        );
    }

    #[test]
    fn a_malformed_runner_time_is_an_error_not_a_skipped_slot() {
        let tz = TimeZone::get("UTC").unwrap();
        for bad in ["13", "13:00:00", "ab:cd", "25:00"] {
            assert!(
                due_times(&[bad.to_string()], &tz, at(20, 10, 0)).is_err(),
                "{bad:?} should not parse"
            );
        }
    }

    #[test]
    fn log_line_renders_from_end_record() {
        let end = serde_json::json!({
            "runner": "cloud",
            "result": "ok",
            "summary": "today.md refreshed (5 active)"
        });
        assert_eq!(
            log_line(&end, date(2026, 8, 29).at(8, 1, 0, 0)),
            "- 2026-08-29 08:01 cloud ok today.md refreshed (5 active)"
        );
    }

    #[test]
    fn log_line_flattens_a_multiline_summary() {
        let end = serde_json::json!({
            "runner": "cloud",
            "result": "WARN",
            "summary": "events pass failed (line1\nline2)"
        });
        let line = log_line(&end, date(2026, 8, 29).at(8, 1, 0, 0));
        assert!(!line.contains('\n'));
        assert_eq!(
            line,
            "- 2026-08-29 08:01 cloud WARN events pass failed (line1 line2)"
        );
    }

    #[test]
    fn runs_of_whitespace_collapse_to_one_space_and_the_ends_are_stripped() {
        // `" ".join(x.split())`, not `x.replace("\n", " ")`.
        let end = serde_json::json!({
            "runner": "local",
            "result": "ok",
            "summary": "  a\t\tb \n\n c  "
        });
        assert_eq!(
            log_line(&end, date(2026, 8, 29).at(8, 1, 0, 0)),
            "- 2026-08-29 08:01 local ok a b c"
        );
    }

    #[test]
    fn an_absent_summary_is_empty_but_a_null_one_is_the_word_none() {
        // Python: `str(end_record.get("summary", ""))`. Absent yields the default; present-and-null
        // yields `str(None)`.
        let when = date(2026, 8, 29).at(8, 1, 0, 0);
        assert_eq!(
            log_line(&serde_json::json!({"runner": "local", "result": "ok"}), when),
            "- 2026-08-29 08:01 local ok "
        );
        assert_eq!(
            log_line(
                &serde_json::json!({"runner": "local", "result": "ok", "summary": null}),
                when
            ),
            "- 2026-08-29 08:01 local ok None"
        );
    }

    // --- F-17: source_reads (v0.4.3 note D4) --------------------------------------------------
    //
    // Every name, address and feed below is made up.

    mod source_reads {
        use super::*;

        const CONFIG: &str = concat!(
            "timezone: America/Chicago\n",
            "ics_url: \"https://lms.example.test/feed.ics\"\n",
            "coursework:\n",
            "  zybooks:\n",
            "    enabled: true\n",
            "  vhl:\n",
            "    enabled: true\n",
            "calendars:\n",
            "  - name: personal\n",
            "    ics_url: https://cal.example.test/a.ics\n",
            "  - name: google\n",
            "    ics_url: 'cloud:google'\n",
            "  - name: empty\n",
            "    ics_url: ''\n",
        );

        fn vault(tag: &str, config: &str) -> PathBuf {
            let v = scratch(&format!("reads-{tag}"));
            std::fs::create_dir_all(v.join("config")).unwrap();
            pystr::write_text(&v.join("config").join("ingest.yaml"), config).unwrap();
            v
        }

        fn day(d: i8, hour: i8) -> Timestamp {
            civil_date(2026, 8, d).at(hour, 0, 0, 0).to_zoned(TimeZone::UTC).unwrap().timestamp()
        }

        const NOW_DAY: i8 = 29;

        /// One whole run: start, each step, end. Returns the end record's `ts`.
        fn run(v: &Path, runner: &str, when: Timestamp, result: &str, steps: &[(&str, &str, i64, &str)]) -> String {
            let rid = start_run(v, runner, Some(when), Some("desk"), None);
            for (name, step_result, items, message) in steps {
                add_step(v, &rid, name, step_result, &[("items", *items)], message, Some(when));
            }
            let end = end_run(v, &rid, result, "x", 0, Some(when), None, &[], Some(runner));
            end["ts"].as_str().unwrap().to_string()
        }

        fn read_of(rows: &[SourceRead], kind: &str, id: &str) -> Option<String> {
            rows.iter()
                .find(|r| r.kind == kind && r.id == id)
                .unwrap_or_else(|| panic!("no {kind} row {id}: {rows:#?}"))
                .last_read
                .clone()
        }

        #[test]
        fn the_rows_are_the_sources_the_config_names() {
            let v = vault("rows", CONFIG);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            let ids: Vec<(&str, &str)> = rows.iter().map(|r| (r.kind, r.id.as_str())).collect();
            assert_eq!(
                ids,
                vec![
                    ("coursework", "zybooks"),
                    ("coursework", "vhl"),
                    ("calendar", "personal"),
                    ("calendar", "google"),
                    ("lms", "lms"),
                ],
                "a feed with no address has no row; a cloud: marker does"
            );
            assert!(rows.iter().all(|r| r.last_read.is_none()), "no run records, so nothing was read");
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_disabled_source_and_an_lms_feed_with_no_address_or_record_have_no_row() {
            let config = "coursework:\n  zybooks:\n    enabled: false\n  vhl:\n    enabled: true\n";
            let v = vault("disabled", config);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, vec!["vhl"]);
            // An account vault keeps the LMS address in the account: an `ingest` record is enough.
            run(&v, "ingest", day(NOW_DAY, 12), "WARN", &[("lms", "WARN", 0, "ingest: fetch failed: x")]);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            assert_eq!(read_of(&rows, "lms", "lms"), None, "a WARN lms step is not a read");
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn zybooks_and_vhl_read_at_the_newest_coursework_run_whose_step_counts() {
            let v = vault("coursework", CONFIG);
            let ok_empty = run(&v, "coursework", day(26, 12), "ok", &[("zybooks", "ok", 0, ""), ("vhl", "ok", 0, "")]);
            let warn_items = run(
                &v,
                "coursework",
                day(27, 12),
                "WARN",
                &[("zybooks", "ok", 4, ""), ("vhl", "WARN", 0, "vhl: fetch failed (x); nothing changed")],
            );
            // A run that fails as a whole leaves both steps ok with no items: not a read.
            run(&v, "coursework", day(28, 12), "WARN", &[("zybooks", "ok", 0, ""), ("vhl", "ok", 0, "")]);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            assert_eq!(read_of(&rows, "coursework", "zybooks"), Some(warn_items), "ok step with items in a WARN run");
            assert_eq!(read_of(&rows, "coursework", "vhl"), Some(ok_empty), "ok step in an ok run, items 0");
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_calendar_feed_reads_at_the_newest_rank_run_that_did_not_fail_it() {
            let v = vault("calendar", CONFIG);
            let both = run(&v, "local", day(26, 17), "ok", &[("calendar", "ok", 0, "")]);
            let skipped_event = run(
                &v,
                "local",
                day(27, 17),
                "WARN",
                &[("calendar", "WARN", 0, "personal: skipped an event with no start\ngoogle: fetch failed (HTTP 500); using snapshot")],
            );
            run(
                &v,
                "local",
                day(28, 17),
                "WARN",
                &[("calendar", "WARN", 0, "personal: fetch failed (not an ICS response); using snapshot\ngoogle: no ics_url")],
            );
            // Another runner's calendar step is not rank's.
            run(&v, "coursework", day(28, 18), "ok", &[("calendar", "ok", 0, "")]);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            assert_eq!(read_of(&rows, "calendar", "personal"), Some(skipped_event), "a skipped event is a read feed");
            assert_eq!(read_of(&rows, "calendar", "google"), Some(both));
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn the_lms_feed_reads_at_the_newest_ingest_run_whose_lms_step_is_ok() {
            let v = vault("lms", CONFIG);
            let good = run(&v, "ingest", day(27, 17), "ok", &[("lms", "ok", 0, "")]);
            run(&v, "ingest", day(28, 17), "WARN", &[("lms", "WARN", 0, "ingest: fetch failed: x")]);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            assert_eq!(read_of(&rows, "lms", "lms"), Some(good));
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_read_older_than_fourteen_days_is_no_read() {
            let v = vault("old", CONFIG);
            run(&v, "ingest", day(14, 17), "ok", &[("lms", "ok", 0, "")]);
            run(&v, "coursework", day(14, 12), "ok", &[("zybooks", "ok", 3, ""), ("vhl", "ok", 3, "")]);
            run(&v, "local", day(14, 17), "ok", &[("calendar", "ok", 0, "")]);
            let rows = source_reads_at(&v, day(NOW_DAY, 20));
            assert!(rows.iter().all(|r| r.last_read.is_none()), "{rows:#?}");
            let inside = run(&v, "ingest", day(16, 17), "ok", &[("lms", "ok", 0, "")]);
            assert_eq!(read_of(&source_reads_at(&v, day(NOW_DAY, 20)), "lms", "lms"), Some(inside));
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn source_reads_never_writes() {
            let v = vault("nowrite", CONFIG);
            run(&v, "ingest", day(27, 17), "ok", &[("lms", "ok", 0, "")]);
            let before = records(&v);
            let _ = source_reads_at(&v, day(NOW_DAY, 20));
            assert_eq!(records(&v), before);
            let empty = scratch("reads-novault");
            std::fs::create_dir_all(&empty).unwrap();
            assert_eq!(source_reads_at(&empty, day(NOW_DAY, 20)), Vec::new(), "no config, no rows");
            assert!(!empty.join("state").exists());
            let _ = std::fs::remove_dir_all(&v);
            let _ = std::fs::remove_dir_all(&empty);
        }
    }

    #[test]
    fn runner_settings_reads_device_and_scheduler_and_load_runners_config_still_ignores_them() {
        let d = std::env::temp_dir().join(format!("qo-runners-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("runners.yaml");
        std::fs::write(&p, "runners:\n  - name: cloud\n    times: [\"13:00\"]\n  - name: local\n    times: [\"12:00\", \"18:00\"]\n    tz: America/Chicago\n    grace_minutes: 20\n    device: BOX-1\n    scheduler: app\n").unwrap();
        let s = runner_settings(&p, "local");
        assert_eq!(s.device.as_deref(), Some("BOX-1"));
        assert_eq!(s.scheduler, crate::schedule::SchedulerMode::App);
        assert_eq!(runner_settings(&p, "cloud").scheduler, crate::schedule::SchedulerMode::Script);
        assert_eq!(load_runners_config(&p).unwrap().len(), 2, "unknown keys in an entry are ignored (cutover plan Task 1)");
    }

    // --- F-23: set_local_times and state/schedule-changed.json (v0.4.3 note D6, F-23 plan) ------
    //
    // Every time zone, device name and time below is made up.

    mod update_times {
        use super::*;

        /// `config/runners.yaml` as the wizard writes it (`scaffold::runners_yaml`), with `nl` as
        /// every line's ending.
        fn wizard_file(nl: &str) -> String {
            [
                "runners:",
                "  - name: local",
                "    times: ['12:00', '18:00']",
                "    tz: 'UTC'",
                "    grace_minutes: 20",
                "    device: 'BOX-1'",
                "    scheduler: app",
            ]
            .iter()
            .map(|line| format!("{line}{nl}"))
            .collect()
        }

        fn vault_with(tag: &str, runners: &str) -> PathBuf {
            let v = scratch(&format!("times-{tag}"));
            std::fs::create_dir_all(v.join("config")).unwrap();
            std::fs::write(v.join("config").join("runners.yaml"), runners.as_bytes()).unwrap();
            v
        }

        fn runners_bytes(v: &Path) -> Vec<u8> {
            std::fs::read(v.join("config").join("runners.yaml")).unwrap()
        }

        fn marker(v: &Path) -> PathBuf {
            v.join("state").join(SCHEDULE_CHANGED)
        }

        fn strings(times: &[&str]) -> Vec<String> {
            times.iter().map(|t| t.to_string()).collect()
        }

        fn ten() -> Timestamp {
            at(10, 0, 0)
        }

        /// The files in `config/` and `state/`, so a refusal can be shown to leave no temp file.
        fn listing(v: &Path) -> Vec<String> {
            let mut out = Vec::new();
            for dir in ["config", "state"] {
                if let Ok(entries) = std::fs::read_dir(v.join(dir)) {
                    for e in entries.flatten() {
                        out.push(format!("{dir}/{}", e.file_name().to_string_lossy()));
                    }
                }
            }
            out.sort();
            out
        }

        #[test]
        fn a_save_changes_only_the_times_line_and_keeps_its_ending() {
            for nl in ["\r\n", "\n"] {
                let original = wizard_file(nl);
                let v = vault_with(if nl == "\n" { "lf" } else { "crlf" }, &original);
                set_local_times(&v, &strings(&["18:00", "08:00"]), Some(ten())).unwrap();
                let expected = original.replace("['12:00', '18:00']", "['08:00', '18:00']");
                assert_eq!(String::from_utf8(runners_bytes(&v)).unwrap(), expected, "ending {nl:?}");
                assert_eq!(listing(&v), vec!["config/runners.yaml", "state/schedule-changed.json"]);
                let _ = std::fs::remove_dir_all(&v);
            }
        }

        #[test]
        fn a_times_line_keeps_its_own_ending_in_a_mixed_file() {
            let original = wizard_file("\r\n").replace("['12:00', '18:00']\r\n", "['12:00', '18:00']\n");
            let v = vault_with("mixed", &original);
            set_local_times(&v, &strings(&["09:00"]), Some(ten())).unwrap();
            let expected = original.replace("['12:00', '18:00']\n", "['09:00']\n");
            assert_eq!(String::from_utf8(runners_bytes(&v)).unwrap(), expected);
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn the_scheduler_reads_the_saved_times_right_after_a_save() {
            // `scheduler::local_runner` is this call and a find on `local` (`scheduler.rs:558-560`).
            let v = vault_with("scheduler", &wizard_file("\r\n"));
            set_local_times(&v, &strings(&["21:30", "07:15", "14:00"]), Some(ten())).unwrap();
            let local = load_runners_config(&v.join("config").join("runners.yaml"))
                .unwrap()
                .into_iter()
                .find(|r| r.name == "local")
                .unwrap();
            assert_eq!(local.times, strings(&["07:15", "14:00", "21:30"]));
            assert_eq!(local.tz, "UTC");
            assert_eq!(local.grace_minutes, 20);
            let settings = runner_settings(&v.join("config").join("runners.yaml"), "local");
            assert_eq!(settings.device.as_deref(), Some("BOX-1"));
            assert_eq!(settings.scheduler, crate::schedule::SchedulerMode::App);
            let _ = std::fs::remove_dir_all(&v);
        }

        fn refused(tag: &str, runners: &str, times: &[&str]) -> String {
            let v = vault_with(tag, runners);
            let before = runners_bytes(&v);
            let err = set_local_times(&v, &strings(times), Some(ten())).unwrap_err();
            assert_eq!(runners_bytes(&v), before, "{tag}: runners.yaml changed");
            assert!(!marker(&v).exists(), "{tag}: a marker was written");
            assert_eq!(listing(&v), vec!["config/runners.yaml"], "{tag}: a file was left behind");
            let _ = std::fs::remove_dir_all(&v);
            err
        }

        #[test]
        fn a_list_the_rules_refuse_writes_nothing_and_says_why() {
            let file = wizard_file("\r\n");
            assert_eq!(refused("empty", &file, &[]), "Choose at least one update time.");
            assert_eq!(
                refused("four", &file, &["01:00", "07:00", "13:00", "19:00"]),
                "Knowlu updates at most three times a day."
            );
            for bad in ["8:00", "24:00", "12:60", "noon"] {
                assert_eq!(
                    refused("bad", &file, &["18:00", bad]),
                    format!("\"{bad}\" is not a time. Write it as HH:MM, from 00:00 to 23:59.")
                );
            }
            assert_eq!(refused("repeat", &file, &["12:00", "18:00", "12:00"]), "12 PM is there twice.");
            assert_eq!(refused("repeat-min", &file, &["07:30", "18:00", "07:30"]), "7:30 AM is there twice.");
            assert_eq!(
                refused("close", &file, &["14:00", "12:00"]),
                "12 PM and 2 PM are less than three hours apart."
            );
            assert_eq!(
                refused("midnight", &file, &["01:00", "23:00"]),
                "11 PM and 1 AM are less than three hours apart."
            );
            assert_eq!(
                refused("midnight-min", &file, &["00:05", "22:45"]),
                "10:45 PM and 12:05 AM are less than three hours apart."
            );
        }

        #[test]
        fn a_file_edited_by_hand_is_refused_and_left_alone() {
            let words = "The update times in this vault's settings file were edited by hand. Change them there.";
            let no_local = "runners:\r\n  - name: cloud\r\n    times: ['13:00']\r\n";
            assert_eq!(refused("nolocal", no_local, &["08:00"]), words);
            let split = "runners:\r\n  - name: local\r\n    times:\r\n      - '12:00'\r\n      - '18:00'\r\n    tz: 'UTC'\r\n";
            assert_eq!(refused("split", split, &["08:00"]), words);
            let wrapped = "runners:\r\n  - name: local\r\n    times: ['12:00',\r\n      '18:00']\r\n    tz: 'UTC'\r\n";
            assert_eq!(refused("wrapped", wrapped, &["08:00"]), words);
        }

        #[test]
        fn an_edit_that_would_change_anything_else_is_refused() {
            // A block scalar holding a line the finder takes for the times line: the edit would
            // change the note and leave the times as they were, so the parse check refuses it.
            let tricky = concat!(
                "runners:\n",
                "  - name: local\n",
                "    note: |\n",
                "      times: ['01:00']\n",
                "    times: ['12:00', '18:00']\n",
                "    tz: 'UTC'\n",
            );
            assert_eq!(
                refused("tricky", tricky, &["08:00"]),
                "Saving would change more of this vault's settings file than its update times, so nothing was saved."
            );
        }

        #[test]
        fn the_marker_is_dumps_value_with_the_time_of_the_save_and_the_old_list() {
            let v = vault_with("markerbytes", &wizard_file("\r\n"));
            std::fs::create_dir_all(v.join("state")).unwrap();
            std::fs::write(marker(&v), "{\"cloud\": {\"at\": \"2026-08-01T00:00:00.000Z\", \"was\": [\"13:00\"]}}\n").unwrap();
            set_local_times(&v, &strings(&["09:00", "18:00"]), Some(ten())).unwrap();
            let expected = serde_json::json!({
                "cloud": {"at": "2026-08-01T00:00:00.000Z", "was": ["13:00"]},
                "local": {"at": "2026-08-29T10:00:00.000Z", "was": ["12:00", "18:00"]},
            });
            let bytes = std::fs::read_to_string(marker(&v)).unwrap();
            assert_eq!(bytes, format!("{}\n", crate::ledger::dumps_value(&expected)));
            assert_eq!(
                bytes,
                "{\"cloud\": {\"at\": \"2026-08-01T00:00:00.000Z\", \"was\": [\"13:00\"]}, \"local\": {\"at\": \"2026-08-29T10:00:00.000Z\", \"was\": [\"12:00\", \"18:00\"]}}\n"
            );
            let _ = std::fs::remove_dir_all(&v);
        }

        fn rows(v: &Path, now: Timestamp) -> Vec<(String, &'static str)> {
            expected_status(v, now).unwrap().into_iter().map(|r| (r.due, r.status)).collect()
        }

        fn on(d: i8, hour: i8, minute: i8) -> Timestamp {
            civil_date(2026, 8, d).at(hour, minute, 0, 0).to_zoned(TimeZone::UTC).unwrap().timestamp()
        }

        #[test]
        fn a_new_time_already_past_at_the_save_is_not_missing_and_a_later_one_is_judged() {
            // 12:00 and 18:00 become 08:00 and 12:00 at 10:00. Yesterday's 12:00 ran.
            let v = vault_with("moved", &wizard_file("\r\n"));
            let rid = start_run(&v, "local", Some(on(28, 12, 1)), Some("desk"), None);
            end_run(&v, &rid, "ok", "x", 0, Some(on(28, 12, 5)), None, &[], Some("local"));
            set_local_times(&v, &strings(&["08:00", "12:00"]), Some(ten())).unwrap();
            assert_eq!(
                rows(&v, on(29, 10, 30)),
                vec![("2026-08-28T12:00:00Z".to_string(), "seen")],
                "today's 08:00 was not a time before the save"
            );
            // Today's 12:00 is after the save: judged as any day's, and it did not run.
            assert_eq!(
                rows(&v, on(29, 13, 0)),
                vec![("2026-08-29T12:00:00Z".to_string(), "missing")]
            );
            // Tomorrow's 08:00 is after the save too.
            assert_eq!(
                rows(&v, on(30, 9, 0)),
                vec![
                    ("2026-08-29T12:00:00Z".to_string(), "missing"),
                    ("2026-08-30T08:00:00Z".to_string(), "missing"),
                ]
            );
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_kept_time_that_did_not_run_still_reads_missing() {
            // 12:00 and 18:00 become 09:00 and 18:00 at 10:00; yesterday's 18:00 never ran.
            let v = vault_with("kept", &wizard_file("\n"));
            set_local_times(&v, &strings(&["09:00", "18:00"]), Some(ten())).unwrap();
            assert_eq!(
                rows(&v, on(29, 10, 30)),
                vec![("2026-08-28T18:00:00Z".to_string(), "missing")]
            );
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_time_a_save_added_reads_as_new_after_a_second_save_the_same_day() {
            // 12:00 and 18:00 become 08:00 and 18:00 at 10:00, then 08:00 and 21:00 at 10:05.
            // 08:00 was added by the first save, so today's 08:00 is not owed by the old list.
            let v = vault_with("twosaves", &wizard_file("\r\n"));
            set_local_times(&v, &strings(&["08:00", "18:00"]), Some(on(29, 10, 0))).unwrap();
            set_local_times(&v, &strings(&["08:00", "21:00"]), Some(on(29, 10, 5))).unwrap();
            assert_eq!(rows(&v, on(29, 10, 30)), vec![]);
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_time_kept_through_two_saves_that_did_not_run_still_reads_missing() {
            // 12:00 and 18:00 become 09:00 and 18:00 at 10:00, then 09:00, 18:00 and 23:00 at
            // 10:05; yesterday's 18:00 never ran.
            let v = vault_with("twokept", &wizard_file("\n"));
            set_local_times(&v, &strings(&["09:00", "18:00"]), Some(on(29, 10, 0))).unwrap();
            set_local_times(&v, &strings(&["09:00", "18:00", "23:00"]), Some(on(29, 10, 5))).unwrap();
            assert_eq!(
                rows(&v, on(29, 10, 30)),
                vec![("2026-08-28T18:00:00Z".to_string(), "missing")]
            );
            let _ = std::fs::remove_dir_all(&v);
        }

        #[test]
        fn a_broken_marker_or_none_changes_nothing() {
            let file = wizard_file("\r\n").replace("['12:00', '18:00']", "['08:00', '12:00']");
            let v = vault_with("broken", &file);
            let now = on(29, 10, 30);
            let plain = rows(&v, now);
            assert_eq!(
                plain,
                vec![
                    ("2026-08-28T12:00:00Z".to_string(), "missing"),
                    ("2026-08-29T08:00:00Z".to_string(), "missing"),
                ]
            );
            std::fs::create_dir_all(v.join("state")).unwrap();
            for broken in [
                "not json",
                "[1]",
                "{\"local\": 3}",
                "{\"local\": {\"was\": [\"12:00\"]}}",
                "{\"local\": {\"at\": \"yesterday\", \"was\": [\"12:00\"]}}",
                "{\"local\": {\"at\": \"2026-08-29T10:00:00.000Z\"}}",
                "{\"local\": {\"at\": \"2026-08-29T10:00:00.000Z\", \"was\": \"12:00\"}}",
                "{\"nobody\": {\"at\": \"2026-08-29T10:00:00.000Z\", \"was\": []}}",
            ] {
                std::fs::write(marker(&v), broken).unwrap();
                assert_eq!(rows(&v, now), plain, "{broken}");
            }
            let _ = std::fs::remove_dir_all(&v);
        }
    }
}
