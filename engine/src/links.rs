//! Open on a task (v0.4.7): the one rule for a task's page address, the frontmatter key `link`
//! (spec `docs/specs/2026-12-02-open-on-a-task-design.md`, D1 and D4-D10; plan
//! `docs/plans/2026-12-02-v047-open-on-a-task-plan.md` §2).
//!
//! **On the contract list** (CLAUDE.md). The app's opener hands what [`task_link`] answers to
//! `ShellExecuteW`, which runs whatever Windows has a handler for: a file, a program, `file:`,
//! `ms-settings:`. One crafted string let through here can start a program as the student. So every
//! link is judged by the same three steps, in this order, on every click:
//! 1. **D5, the form** ([`form_ok`]): exactly `https://`, printable ASCII from the URL grammar, a
//!    strict `%`, no userinfo, no port but `443`, a DNS name for a host ([`host_ok`]), under 2048
//!    characters. Written by hand, with no URL crate: a general parser accepts more than this needs.
//! 2. **D6, the allow-list** ([`host_matches`]): the homework sites ([`HOMEWORK_HOSTS`]) and exactly
//!    the school's host this device learned from its own feed ([`school_host`], D7). Nothing a vault's
//!    config, a synced note or the student adds can widen it.
//! 3. **D10, the sentence** ([`verdict`]): which of three lines a refused link shows. `created_by`
//!    picks the words, never the outcome.
//!
//! Beside the rule: the lookup by id the opener calls ([`task_link`], D8), the guard a source asks
//! before it backfills a link ([`source_may_set_link`], D4), and the line a source's template gains
//! on create ([`with_link_line`], D1).
//!
//! **Nothing here prints a link or a host**, and nothing here writes a note: the one file written is
//! the device-local `state/school-host.json`, through [`record_school_host`].

use std::path::Path;

use serde_json::Value as Json;
use serde_yaml_ng::{Mapping, Value as Yaml};

use crate::journal::{latest_by_field, Journal};

/// The frontmatter key (D1).
const FIELD: &str = "link";

/// D5: the one prefix, lowercase, exactly.
const PREFIX: &str = "https://";

/// D5: a link of this many characters or more is refused, the cap `external_url_allowed` uses
/// (`app/src/account.rs:2349-2351`).
const LINK_CAP: usize = 2048;

/// D5: the longest host, and the longest label in it.
const HOST_MAX: usize = 253;
const LABEL_MAX: usize = 63;

/// D5: the characters a link may hold besides ASCII letters and digits. Never a space, a control
/// character, `"`, `<`, `>`, `\`, `^`, `` ` ``, `{`, `|`, `}`, `[` or `]`, and nothing outside ASCII,
/// so the JSON-quoted value is always one line with no escape (D1), and no placeholder fits in it.
const PUNCTUATION: &[u8] = b"-._~:/?#@!$&'()*+,;=%";

/// D6: the homework sites' hosts, by D6's grammar ([`host_matches`]): the relay's two rows
/// (`docs/specs/2026-09-17-c5-relay-fetch-design.md:229-232`).
///
/// **U6:** `engine/src/sites.rs` was not on `origin/main` when T2 started (`4b3601d9`), so the list
/// lives here. When the site table lands, its rows' `hosts` replace this constant
/// (`contract-engineer`'s edit), and `engine/tests/task_links.rs` passes unchanged: it tests the list
/// by behaviour and never names it.
///
/// **U4:** not answered when T2 merged, so its default holds (plan §4 T0): D6's two exact VHL hosts.
/// A dashboard on another `vhlcentral.com` host still gets its link (D2) and Details names the host
/// (D10's sentence 1), so the miss is visible. If VHL's dashboard host is found to vary,
/// `*.vhlcentral.com` replaces the two here for opening only, and stays out of the site table, whose
/// hosts are the hosts a password goes to.
pub const HOMEWORK_HOSTS: [&str; 3] = ["*.zybooks.com", "www.vhlcentral.com", "m3a.vhlcentral.com"];

/// D7: the school's host, vault-relative, under the device-local `state/` (never synced,
/// `engine/src/sync.rs:1487`).
const SCHOOL_HOST_DIR: &str = "state";
const SCHOOL_HOST_NAME: &str = "school-host.json";

/// The `created_by` of the school system's feed notes (`ingest.rs`'s three templates), the one source
/// D10's sentence 2 is for.
const FEED_SOURCE: &str = "blackboard";

/// D10's sentence 3: a link that fails D5.
pub const REFUSED_NOT_SECURE: &str = "Knowlu doesn't open this link. It isn't a secure web address.";

/// D10's sentence 2: a feed note's link that passes D5 but not D6, while no school host can be read.
pub const REFUSED_SCHOOL_UNKNOWN: &str = "Knowlu can't open this link yet. It doesn't know your school's site.";

/// D10's sentence 1: a link that passes D5 on a host D6 does not list. It names the host, never the
/// address.
pub fn refused_other_host(host: &str) -> String {
    format!("Knowlu doesn't open this link. It goes to {host}, which isn't one of your sites.")
}

/// [`task_link`]'s refusals before [`verdict`] (plan §2). No button reaches them, because the page
/// draws Open only behind a link that opens; the app's opener answers them if its call is forged.
pub const REFUSED_NO_SUCH_TASK: &str = "Knowlu can't find this task.";
pub const REFUSED_NOT_A_TASK: &str = "Knowlu opens links on tasks only.";
pub const REFUSED_NO_LINK: &str = "This task has no link to open.";

/// D5: does this link have the form Knowlu opens? Exactly [`host_of`]`(link).is_some()`.
pub fn form_ok(link: &str) -> bool {
    host_of(link).is_some()
}

/// D5's host rule alone, on a **lowercased** host: two or more labels of `[a-z0-9-]`, each 1 to 63
/// characters, none starting or ending with `-`, at most 253 characters in all, and a last label the
/// browser does not read as a number. So never an IP literal, a trailing dot, a port, a path, a
/// wildcard, userinfo, a percent-encoding or anything outside ASCII. An uppercase letter fails: every
/// caller lowercases first ([`host_of`], [`school_host`], [`record_school_host`], [`verdict`]).
///
/// "A number" is the WHATWG URL parser's "ends in a number", which Chromium and Edge apply: a last
/// label that is all digits, or `0x` followed by zero or more hex digits. Such a host is parsed as
/// an IPv4 address, so `1.2.3.0x4` opens 1.2.3.4 and `0x7f.0x0.0x0.0x1` opens 127.0.0.1.
pub fn host_ok(host: &str) -> bool {
    if host.len() > HOST_MAX {
        return false;
    }
    let label_ok = |label: &str| {
        (1..=LABEL_MAX).contains(&label.len())
            && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    let labels: Vec<&str> = host.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|&label| label_ok(label))
        && labels.last().is_some_and(|last| {
            !last.bytes().all(|b| b.is_ascii_digit())
                && !(last.starts_with("0x") && last[2..].bytes().all(|b| b.is_ascii_hexdigit()))
        })
}

/// D5, whole: the lowercased host of a link that passes the form rule, and `None` for any other.
///
/// The checks, each of which refuses on its own: under 2048 characters; the exact prefix `https://`;
/// every character in D5's set ([`PUNCTUATION`], ASCII letters and digits); every `%` followed by two
/// hex digits; then the authority, which runs from the prefix to the first `/`, `?` or `#`: no `@` in
/// it at all (an `@` past it is path, query or fragment), a port that is absent or exactly `443`
/// (`:`, `:0443`, `:443:443` are refused), and a host that passes [`host_ok`] once lowercased.
pub fn host_of(link: &str) -> Option<String> {
    if link.len() >= LINK_CAP {
        return None;
    }
    let rest = link.strip_prefix(PREFIX)?;
    if !link.bytes().all(|b| b.is_ascii_alphanumeric() || PUNCTUATION.contains(&b)) {
        return None;
    }
    if !percents_ok(link.as_bytes()) {
        return None;
    }
    // Every byte is ASCII by now, so these slices fall on character boundaries.
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.contains('@') {
        return None;
    }
    let host = match authority.split_once(':') {
        Some((host, "443")) => host,
        Some(_) => return None,
        None => authority,
    };
    let host = host.to_ascii_lowercase();
    host_ok(&host).then_some(host)
}

/// Every `%` starts a `%XX` pair of hex digits, in either case.
fn percents_ok(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let pair = bytes.get(i + 1..i + 3);
            if !pair.is_some_and(|pair| pair.iter().all(u8::is_ascii_hexdigit)) {
                return false;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    true
}

/// D6's matcher, on a lowercased host: a pattern is an exact host, or `*.` and a domain of two or
/// more labels, which matches a **strict** subdomain. So `*.zybooks.com` matches
/// `learn.zybooks.com` and `zyserver.zybooks.com`, and never `zybooks.com`, `evilzybooks.com` or
/// `zybooks.com.evil.example`. A pattern of any other shape (a bare `*`, `*.com`, a scheme, a port,
/// a path) matches nothing, and so does a host that fails [`host_ok`].
pub fn host_matches(pattern: &str, host: &str) -> bool {
    if !host_ok(host) {
        return false;
    }
    match pattern.strip_prefix("*.") {
        Some(domain) => {
            host_ok(domain)
                && host
                    .strip_suffix(domain)
                    .and_then(|head| head.strip_suffix('.'))
                    .is_some_and(|head| !head.is_empty())
        }
        None => host_ok(pattern) && host == pattern,
    }
}

/// D7: the school's host, as `state/school-host.json` holds it (`{"host": "<host>"}`), lowercased.
/// `None` when the file is absent or unreadable, does not parse as a JSON object, has no string
/// `host`, or names a host that fails [`host_ok`]. Reads; never writes, never panics.
pub fn school_host(vault: &Path) -> Option<String> {
    let bytes = std::fs::read(vault.join(SCHOOL_HOST_DIR).join(SCHOOL_HOST_NAME)).ok()?;
    let Json::Object(doc) = serde_json::from_slice::<Json>(&bytes).ok()? else {
        return None;
    };
    let host = doc.get("host")?.as_str()?.to_ascii_lowercase();
    host_ok(&host).then_some(host)
}

/// D7: records the school's host for this device. The host is lowercased, then written as one JSON
/// object, `{"host": "<host>"}`, and a newline, through `ledger::dumps_value` (the crate's one JSON
/// writer), to a temporary file beside the real one that is then renamed over it, so a crash
/// mid-write leaves the old file whole (as `commitments::write_state_file` does, plan P8).
///
/// `Ok(false)`, and nothing written or created, for a host that fails [`host_ok`]: a file that would
/// read back as no host is never written, and an existing one is left alone. `Ok(true)` once written.
pub fn record_school_host(vault: &Path, host: &str) -> std::io::Result<bool> {
    let host = host.to_ascii_lowercase();
    if !host_ok(&host) {
        return Ok(false);
    }
    let bytes = format!("{}\n", crate::ledger::dumps_value(&serde_json::json!({ "host": host })));
    let dir = vault.join(SCHOOL_HOST_DIR);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(SCHOOL_HOST_NAME);
    let tmp = dir.join(format!("{SCHOOL_HOST_NAME}.tmp{}", std::process::id()));
    let placed = std::fs::write(&tmp, bytes.as_bytes()).and_then(|()| std::fs::rename(&tmp, &path));
    if let Err(e) = placed {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(true)
}

/// D1: the note's `link`. `None` when the key is absent, `null`, `""`, or not a string. Any other
/// string is the link, good or bad: [`verdict`] judges it.
pub fn link_of(meta: &Mapping) -> Option<String> {
    match crate::yaml::get(meta, FIELD) {
        Some(Yaml::String(link)) if !link.is_empty() => Some(link.clone()),
        _ => None,
    }
}

/// D5, then D6, then D10's choice of sentence. Pure: the school's host comes in as an argument.
///
/// - A link that fails D5: sentence 3 ([`REFUSED_NOT_SECURE`]).
/// - A host matching a homework pattern, or equal to the school's host: `Ok`.
/// - Otherwise sentence 2 ([`REFUSED_SCHOOL_UNKNOWN`]) on the feed's own note while no school host
///   can be read (`None`, or a host that fails [`host_ok`] once lowercased), and sentence 1
///   ([`refused_other_host`]) in every other case.
///
/// `created_by` only picks the words; it never lets a link open, because any writer can set it.
pub fn verdict(link: &str, school_host: Option<&str>, created_by: Option<&str>) -> Result<(), String> {
    let Some(host) = host_of(link) else {
        return Err(REFUSED_NOT_SECURE.to_string());
    };
    if HOMEWORK_HOSTS.iter().any(|pattern| host_matches(pattern, &host)) {
        return Ok(());
    }
    let school = school_host.map(str::to_ascii_lowercase).filter(|school| host_ok(school));
    if school.as_deref() == Some(host.as_str()) {
        return Ok(());
    }
    if school.is_none() && created_by == Some(FEED_SOURCE) {
        Err(REFUSED_SCHOOL_UNKNOWN.to_string())
    } else {
        Err(refused_other_host(&host))
    }
}

/// D6: [`verdict`] with this vault's school host ([`school_host`]).
pub fn openable(vault: &Path, link: &str, created_by: Option<&str>) -> Result<(), String> {
    verdict(link, school_host(vault).as_deref(), created_by)
}

/// D8: the link the app's opener may hand the browser, for the note with this exact id.
///
/// The id is looked up by exact key in `ids::build_index`; a path, a stem or an address finds
/// nothing. Only a note in `tasks/` or `archive/` is accepted; its `link` ([`link_of`]) is judged by
/// [`openable`] with the note's own `created_by`. Each refusal is a sentence, and none holds an
/// address. Reads the vault; never writes.
pub fn task_link(vault: &Path, id: &str) -> Result<String, String> {
    let index = crate::ids::build_index(vault);
    let Some(path) = index.get(id) else {
        return Err(REFUSED_NO_SUCH_TASK.to_string());
    };
    let rel = crate::ids::rel(vault, path);
    if !matches!(rel.split_once('/'), Some(("tasks" | "archive", _))) {
        return Err(REFUSED_NOT_A_TASK.to_string());
    }
    let Some(meta) = crate::ids::read_meta(path) else {
        return Err(REFUSED_NO_SUCH_TASK.to_string());
    };
    let Some(link) = link_of(&meta) else {
        return Err(REFUSED_NO_LINK.to_string());
    };
    let created_by = crate::yaml::get(&meta, "created_by").and_then(crate::yaml::text);
    openable(vault, &link, created_by.as_deref())?;
    Ok(link)
}

/// D4's guard: may a source set this note's `link` now? Judge once, and an edit not yet journaled
/// survives.
///
/// - `false` for an id that is not a valid note id (plan P11): there is nothing to look up.
/// - `false` when the student set `link` (`Journal::human_set`): a human `set` record, or a human
///   `create` whose `new` holds `link`, under either human token, at any time, whatever came after
///   it. The `create` half matters: `rank` journals a note made by hand, or a copy of a source's
///   note that `ensure_ids` re-id'd, as the student's `create` with its whole frontmatter
///   (`passes::detect_external`), and that link is the student's though no `set` follows it. A
///   human `create` with no `link` key decides nothing, so a hand-made task is still backfilled.
/// - Otherwise `true` exactly when the link on disk equals the journal's last value for
///   `(id, link)`: the `new` of `journal::latest_by_field`'s entry, folded over **all** the note's
///   records (plan P9), because a note a source created with its link holds it inside the `create`
///   record's `new`, which carries no `field`. When the two differ, the edit is the student's and
///   `rank` has not journaled it yet, so the source leaves it, deleted links included.
///
/// An absent line, `null`, `""` and no journal entry all count as none.
pub fn source_may_set_link(journal: &mut Journal, id: &str, on_disk: Option<&Yaml>) -> bool {
    if !crate::ids::is_id(id) {
        return false;
    }
    if journal.human_set(id, FIELD).is_some() {
        return false;
    }
    let records = journal.records_for(id, None);
    let last = latest_by_field(&records)
        .remove(&(id.to_string(), FIELD.to_string()))
        .and_then(|record| record.get("new").cloned());
    none_if_empty(last) == none_if_empty(on_disk.map(crate::yaml::to_json))
}

/// D1 and D4: `null` and `""` are no link.
fn none_if_empty(value: Option<Json>) -> Option<Json> {
    value.filter(|v| !v.is_null() && v.as_str() != Some(""))
}

/// D1 (plan P12): the template with one more frontmatter line, `link: "<url>"`, placed immediately
/// before the closing `---` by the rule `write::create` uses for `id:`
/// (`ingest::apply_frontmatter_fields_to_text`), and quoted by `write::to_literal`, the rule
/// backfill uses, so a link reads the same however it arrived.
///
/// Called before any placeholder is filled, so no title or body can move where the line lands, and
/// a link cannot hold a placeholder: D5 refuses `{` and `}`. The template comes back byte for byte
/// for `None`, for a link that fails [`form_ok`], and for a template with no frontmatter. Hosts are
/// not judged here: D6 decides at the click (a feed's link is written before its school host is
/// known).
pub fn with_link_line(template: &str, link: Option<&str>) -> String {
    let Some(link) = link.filter(|link| form_ok(link)) else {
        return template.to_string();
    };
    let literal = crate::write::to_literal(&Yaml::String(link.to_string()));
    crate::ingest::apply_frontmatter_fields_to_text(template, &[(FIELD.to_string(), literal)], "template")
        .unwrap_or_else(|_| template.to_string())
}
