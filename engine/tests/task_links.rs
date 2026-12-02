//! v0.4.7 T1b: the link rule's tests (`engine/src/links.rs`; spec
//! `docs/specs/2026-12-02-open-on-a-task-design.md` D1, D4-D8, D10 and §7; plan
//! `docs/plans/2026-12-02-v047-open-on-a-task-plan.md` §2 and §4 T1b).
//!
//! **On the contract list** (CLAUDE.md): only `contract-engineer` edits this file, and
//! `contract-reviewer` reads every diff. It is written before `links.rs` exists, so it does not
//! compile until T2 adds the module, by design (spec `:579-582`).
//!
//! **Why it matters.** `links.rs` decides which string reaches `ShellExecuteW`, which runs whatever
//! Windows has a handler for. One crafted string let through can start a program as the student;
//! one good link refused is a task that silently loses its Open. Each case is one of the two.
//!
//! **The allow-list is tested by behaviour, never by the constant's contents.** Every case holds
//! whatever T0 finds about VHL's host (U4) and after the homework hosts fold into `sites.rs` (U6),
//! and no case names `HOMEWORK_HOSTS`. The one case that turns on U4 is held, as the plan says: T2
//! adds it (see the allow-list section).
//!
//! **The sentences are compared with `links`' own constants**, not with their words: T2 takes them
//! from spec `:289-291`, and `console-ui` may have them tightened (plan §2). The one phrase pinned
//! is sentence 2's "doesn't know your school's site", which spec §7 quotes as the test's own words.
//!
//! Every host, address, id and note is made up. Each vault is built inline under the temp
//! directory and removed when its test ends; no fixture is read or added.

use std::path::{Path, PathBuf};

use knowlu_engine::journal::{make_record, Journal, NewRecord, HUMAN_ACTOR, LEGACY_HUMAN_ACTOR};
use knowlu_engine::links;
use knowlu_engine::write::WriteContext;
use knowlu_engine::{coursework, ids, ingest, ledger, write, yaml};
use serde_json::{json, Value as Json};
use serde_yaml_ng::{Mapping, Value as Yaml};

// ---------------------------------------------------------------------------------------------
// Made-up links and hosts
// ---------------------------------------------------------------------------------------------

/// D2's zyBooks shape: an assignment's first section.
const ZYBOOKS_SECTION: &str = "https://learn.zybooks.com/zybook/X/chapter/1/section/2";
/// D1's VHL example: a due date's page on the dashboard's host, with a query.
const VHL_M3A: &str =
    "https://m3a.vhlcentral.com/courses/1000001/sections/2000001/assignments_by_due_date?due_date=2026-09-21";
/// A school system's host, as `state/school-host.json` would hold it (D7).
const SCHOOL: &str = "blackboard.campus.example";
/// D2.1's shape, on the school's host.
const SCHOOL_LINK: &str = "https://blackboard.campus.example/courses/12/assignments/34";
/// Where D7 keeps the school's host, vault-relative.
const SCHOOL_FILE: &str = "state/school-host.json";
/// The feed's `created_by` (`ingest.rs`'s templates), the one source sentence 2 is for (D10).
const FEED: Option<&str> = Some("blackboard");
/// Every `created_by` a case runs under: it picks the words, never the outcome (D10).
const SOURCES: [Option<&str>; 4] = [None, Some("zybooks"), Some("vhl"), Some("blackboard")];

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

/// A scratch vault under the temp directory, removed when the test ends, pass or fail.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("knowlu-task-links-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for folder in ["tasks", "archive", "approvals"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
        }
        Scratch(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes the note at `rel` with this frontmatter (each line ending `\n`) and a one-line body.
fn note(v: &Path, rel: &str, frontmatter: &str) {
    let path = v.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("---\n{frontmatter}---\n\nBody.\n")).unwrap();
}

/// Writes `state/school-host.json` with exactly these bytes.
fn school_file(v: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(v.join("state")).unwrap();
    std::fs::write(v.join(SCHOOL_FILE), bytes).unwrap();
}

/// The bytes D7 writes for `host`.
fn school_bytes(host: &str) -> String {
    format!("{}\n", ledger::dumps_value(&json!({ "host": host })))
}

/// The names in the vault's `state/`, sorted; empty when there is no `state/`.
fn state_entries(v: &Path) -> Vec<String> {
    let Ok(dir) = std::fs::read_dir(v.join("state")) else { return Vec::new() };
    let mut names: Vec<String> = dir.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// Every folder and file under the vault, with each file's bytes: the "nothing written" oracle.
fn fingerprint(v: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.push((path.clone(), None));
                walk(&path, out);
            } else {
                out.push((path.clone(), Some(std::fs::read(&path).unwrap())));
            }
        }
    }
    let mut out = Vec::new();
    walk(v, &mut out);
    out.sort();
    out
}

/// A zyBooks link of exactly `n` characters.
fn long_link(n: usize) -> String {
    let head = "https://learn.zybooks.com/zybook/X/";
    let link = format!("{head}{}", "a".repeat(n - head.len()));
    assert_eq!(link.len(), n);
    link
}

/// A host of exactly `n` characters under `zybooks.com`: three labels of 63, one more, the domain.
fn long_host(n: usize) -> String {
    let full = "a".repeat(63);
    let host = format!("{full}.{full}.{full}.{}.zybooks.com", "b".repeat(n - 204));
    assert_eq!(host.len(), n);
    host
}

/// Hosts D5's host rule refuses, each for its own reason. Used on both ways a host arrives: the
/// state file (read) and `record_school_host` (written).
fn bad_hosts() -> Vec<String> {
    let mut hosts: Vec<String> = [
        "",
        "localhost",
        "10.0.0.1",
        "blackboard.campus.123",
        "blackboard.campus.0x1f",
        "blackboard.campus.example:443",
        "blackboard.campus.example/x",
        "user@blackboard.campus.example",
        "blackboard.campus.example.",
        ".blackboard.campus.example",
        "blackboard..campus.example",
        "blackboard campus.example",
        "-blackboard.campus.example",
        "blackboard-.campus.example",
        "black_board.campus.example",
        "*.campus.example",
        "https://blackboard.campus.example",
        "[::1]",
        "bl\u{e4}ckboard.campus.example",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    hosts.push(format!("{}.campus.example", "a".repeat(64)));
    hosts.push(long_host(254));
    hosts
}

/// D5 and D6 pass: the link opens with no school host known, whatever the note's source.
fn assert_opens(link: &str) {
    assert!(links::form_ok(link), "D5 must pass {link:?}");
    assert!(links::host_of(link).is_some(), "a link that passes D5 has a host: {link:?}");
    for created_by in SOURCES {
        assert_eq!(links::verdict(link, None, created_by), Ok(()), "{link:?} on a {created_by:?} note");
    }
}

/// D5 fails: sentence 3, whatever the school host and the note's source (D10).
fn assert_not_secure(link: &str) {
    assert!(!links::form_ok(link), "D5 must refuse {link:?}");
    assert_eq!(links::host_of(link), None, "a link that fails D5 has no host: {link:?}");
    for school in [None, Some(SCHOOL)] {
        for created_by in SOURCES {
            assert_eq!(
                links::verdict(link, school, created_by),
                Err(links::REFUSED_NOT_SECURE.to_string()),
                "{link:?} on a {created_by:?} note, school host {school:?}"
            );
        }
    }
}

/// D5 passes and D6 does not. Sentence 1 names the host, except on the feed's own note while no
/// school host can be read, which gets sentence 2 (D10).
fn assert_other_host(link: &str, host: &str) {
    assert!(links::form_ok(link), "D5 must pass {link:?}");
    assert_eq!(links::host_of(link).as_deref(), Some(host), "{link:?}");
    for created_by in SOURCES {
        let unknown = if created_by == FEED {
            links::REFUSED_SCHOOL_UNKNOWN.to_string()
        } else {
            links::refused_other_host(host)
        };
        assert_eq!(links::verdict(link, None, created_by), Err(unknown), "{link:?} on a {created_by:?} note");
        assert_eq!(
            links::verdict(link, Some(SCHOOL), created_by),
            Err(links::refused_other_host(host)),
            "{link:?} on a {created_by:?} note, the school host known"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// D5 and D6: links that open (spec §7, "Opens"), and the edges of D5 that a good link sits on
// ---------------------------------------------------------------------------------------------

#[test]
fn the_zybooks_section_address_opens() {
    assert_opens(ZYBOOKS_SECTION);
}

#[test]
fn a_vhl_m3a_address_with_a_query_opens() {
    assert_opens(VHL_M3A);
}

#[test]
fn port_443_opens() {
    let link = "https://learn.zybooks.com:443/zybook/X/chapter/1/section/2";
    assert_opens(link);
    assert_eq!(links::host_of(link).as_deref(), Some("learn.zybooks.com"), "the port is not part of the host");
}

#[test]
fn an_uppercase_host_opens_matched_lowercased() {
    let link = "https://LEARN.ZyBooks.COM/zybook/X/chapter/1/section/2";
    assert_opens(link);
    assert_eq!(links::host_of(link).as_deref(), Some("learn.zybooks.com"));
}

#[test]
fn the_school_host_from_the_state_file_opens() {
    let s = Scratch::new("school-opens");
    let v = s.path();
    school_file(v, school_bytes(SCHOOL).as_bytes());
    assert_eq!(links::school_host(v).as_deref(), Some(SCHOOL));
    for created_by in SOURCES {
        assert_eq!(links::openable(v, SCHOOL_LINK, created_by), Ok(()), "a {created_by:?} note");
        assert_eq!(links::verdict(SCHOOL_LINK, Some(SCHOOL), created_by), Ok(()), "a {created_by:?} note");
    }
}

#[test]
fn the_homework_sites_open_with_no_state_file() {
    let s = Scratch::new("homework-opens");
    let v = s.path();
    for created_by in SOURCES {
        assert_eq!(links::openable(v, ZYBOOKS_SECTION, created_by), Ok(()), "a {created_by:?} note");
        assert_eq!(links::openable(v, VHL_M3A, created_by), Ok(()), "a {created_by:?} note");
    }
}

/// D5's set, whole: letters, digits and `-._~:/?#@!$&'()*+,;=%`. An `@` past the authority is not
/// userinfo. A rule stricter than D5 would drop good links without a word.
#[test]
fn every_character_the_rule_allows_passes() {
    assert_opens("https://learn.zybooks.com/AZaz09-._~!$&'()*+,;=:@/x%20y?k=v&w=a:b@c/?#top-._~!$&'()*+,;=:@/?");
}

#[test]
fn a_percent_pair_of_hex_digits_passes_in_either_case() {
    assert_opens("https://learn.zybooks.com/zybook/X%2Fy%2fz%C3%A9");
}

/// D5: the authority runs from `https://` to the first `/`, `?` or `#`, or to the end.
#[test]
fn the_authority_ends_at_the_first_slash_question_mark_or_hash() {
    for link in ["https://learn.zybooks.com", "https://learn.zybooks.com?k=v", "https://learn.zybooks.com#top"] {
        assert_opens(link);
        assert_eq!(links::host_of(link).as_deref(), Some("learn.zybooks.com"), "{link:?}");
    }
}

#[test]
fn a_label_of_63_characters_opens() {
    assert_opens(&format!("https://{}.zybooks.com/x", "a".repeat(63)));
}

#[test]
fn a_host_of_253_characters_opens() {
    assert_opens(&format!("https://{}/x", long_host(253)));
}

#[test]
fn a_link_of_2047_characters_opens() {
    assert_opens(&long_link(2047));
}

/// Only the last label may not be all digits (D5); a digit label before it is a name.
#[test]
fn an_all_digit_label_before_the_last_opens() {
    assert_opens("https://123.zybooks.com/x");
}

// ---------------------------------------------------------------------------------------------
// Refused: look-alike addresses (spec §3 row 11), one case each
// ---------------------------------------------------------------------------------------------

#[test]
fn an_allowed_host_as_userinfo_is_refused() {
    assert_not_secure("https://learn.zybooks.com@evil.example/");
}

/// D5: the authority holds no `@` at all. A URL parser would strip the userinfo and open the
/// allowed host after it; the rule refuses the form instead, so no parser's reading is trusted.
#[test]
fn userinfo_before_an_allowed_host_is_refused() {
    for link in [
        "https://evil.example@learn.zybooks.com/x",
        "https://user:pass@learn.zybooks.com/x",
        "https://@learn.zybooks.com/x",
        "https://x@y@learn.zybooks.com/x",
    ] {
        assert_not_secure(link);
    }
}

#[test]
fn a_backslash_before_an_allowed_host_is_refused() {
    assert_not_secure("https://evil.example\\@learn.zybooks.com/");
}

#[test]
fn an_allowed_host_at_the_start_of_another_is_refused() {
    assert_other_host("https://learn.zybooks.com.evil.example/", "learn.zybooks.com.evil.example");
}

#[test]
fn a_domain_ending_like_an_allowed_one_is_refused() {
    assert_other_host("https://evilzybooks.com/", "evilzybooks.com");
}

/// D5: never an IP literal. The browser's URL parser (WHATWG's "ends in a number") reads a host as
/// an IPv4 address when its last label is all digits, or `0x` and hex digits (none at all counts),
/// so `1.2.3.0x4` opens 1.2.3.4 and `0x7f.0x0.0x0.0x1` opens 127.0.0.1. `0X` is the same once
/// lowercased.
#[test]
fn an_ip_literal_is_refused() {
    for link in [
        "https://1.2.3.4/",
        "https://1.2.3.4:443/x",
        "https://2130706433/",
        "https://0x7f.0.0.1/",
        "https://127.1/",
        "https://1.2.3.0x4/",
        "https://1.2.3.0X4/",
        "https://0x7f.0x0.0x0.0x1/",
        "https://learn.zybooks.0x/",
    ] {
        assert_not_secure(link);
    }
}

#[test]
fn an_ipv6_literal_is_refused() {
    assert_not_secure("https://[::1]/");
}

#[test]
fn a_port_other_than_443_is_refused() {
    for link in [
        "https://zybooks.com:8443/",
        "https://learn.zybooks.com:8443/x",
        "https://learn.zybooks.com:80/x",
        "https://learn.zybooks.com:4430/x",
        "https://learn.zybooks.com:x/x",
        // D5 says `:443` exactly: a port read as a number would take these as 443.
        "https://learn.zybooks.com:0443/x",
        "https://learn.zybooks.com:+443/x",
        "https://learn.zybooks.com:443:443/x",
    ] {
        assert_not_secure(link);
    }
}

#[test]
fn a_non_ascii_host_is_refused() {
    // A Cyrillic `е` (U+0435) where the Latin `e` stands.
    assert_not_secure("https://l\u{435}arn.zybooks.com/zybook/X");
}

#[test]
fn a_percent_encoded_host_is_refused() {
    for link in ["https://learn%2Ezybooks.com/", "https://%6Cearn.zybooks.com/"] {
        assert_not_secure(link);
    }
}

#[test]
fn a_trailing_dot_is_refused() {
    assert_not_secure("https://learn.zybooks.com./zybook/X");
}

#[test]
fn an_uppercase_scheme_is_refused() {
    for link in ["HTTPS://learn.zybooks.com/", "Https://learn.zybooks.com/"] {
        assert_not_secure(link);
    }
}

#[test]
fn http_is_refused() {
    assert_not_secure("http://learn.zybooks.com/zybook/X");
}

#[test]
fn a_carriage_return_is_refused() {
    assert_not_secure("https://learn.zybooks.com/zybook/X\r");
}

#[test]
fn a_line_feed_is_refused() {
    assert_not_secure("https://learn.zybooks.com/zybook/X\nstatus: done");
}

#[test]
fn a_link_of_2048_characters_or_more_is_refused() {
    assert_not_secure(&long_link(2048));
    assert_not_secure(&long_link(4096));
}

// ---------------------------------------------------------------------------------------------
// Refused: other schemes and bare paths (spec §3 row 12), one case each
// ---------------------------------------------------------------------------------------------

#[test]
fn a_file_url_is_refused() {
    assert_not_secure("file:///C:/Windows/System32/notepad.exe");
}

#[test]
fn a_javascript_url_is_refused() {
    assert_not_secure("javascript:alert(1)");
}

#[test]
fn an_ms_scheme_is_refused() {
    for link in ["ms-settings:privacy", "ms-msdt:/id", "ms-excel:ofe|u|https://evil.example/x.xlsx"] {
        assert_not_secure(link);
    }
}

#[test]
fn search_ms_is_refused() {
    assert_not_secure("search-ms:query=notepad&crumb=location:C:\\Windows");
}

#[test]
fn a_bare_path_is_refused() {
    for link in [
        "",
        "/zybook/X/chapter/1/section/2",
        "learn.zybooks.com/zybook/X",
        "C:\\Windows\\System32\\calc.exe",
        "\\\\server\\share\\run.exe",
    ] {
        assert_not_secure(link);
    }
}

/// D5: the link starts with exactly `https://`, nothing before it and nothing in its place.
#[test]
fn the_prefix_must_be_exactly_https_and_two_slashes() {
    for link in [
        " https://learn.zybooks.com/x",
        "https:learn.zybooks.com/x",
        "https:/learn.zybooks.com/x",
        "https:\\\\learn.zybooks.com\\x",
        "https//learn.zybooks.com/x",
    ] {
        assert_not_secure(link);
    }
}

// ---------------------------------------------------------------------------------------------
// Refused: the rest of D5's form (spec §7), one case each
// ---------------------------------------------------------------------------------------------

#[test]
fn https_alone_is_refused() {
    assert_not_secure("https://");
}

#[test]
fn an_empty_host_is_refused() {
    for link in ["https:///zybook/X", "https://:443/zybook/X", "https://?k=v", "https://#top"] {
        assert_not_secure(link);
    }
}

#[test]
fn an_empty_port_is_refused() {
    assert_not_secure("https://learn.zybooks.com:/x");
}

#[test]
fn a_one_label_host_is_refused() {
    for link in ["https://localhost/x", "https://zybooks/x"] {
        assert_not_secure(link);
    }
}

#[test]
fn a_label_of_64_characters_is_refused() {
    assert_not_secure(&format!("https://{}.zybooks.com/x", "a".repeat(64)));
}

#[test]
fn a_host_over_253_characters_is_refused() {
    assert_not_secure(&format!("https://{}/x", long_host(254)));
}

#[test]
fn a_label_starting_with_a_hyphen_is_refused() {
    assert_not_secure("https://-learn.zybooks.com/x");
}

#[test]
fn a_label_ending_with_a_hyphen_is_refused() {
    assert_not_secure("https://learn-.zybooks.com/x");
}

#[test]
fn an_empty_label_is_refused() {
    for link in ["https://learn..zybooks.com/x", "https://.learn.zybooks.com/x"] {
        assert_not_secure(link);
    }
}

#[test]
fn a_last_label_of_digits_is_refused() {
    assert_not_secure("https://learn.zybooks.123/x");
}

#[test]
fn a_percent_without_two_hex_digits_is_refused() {
    for tail in ["%", "%2", "%G1", "%2G", "%%41", "%2%41", "?k=%zz", "#%"] {
        assert_not_secure(&format!("https://learn.zybooks.com/zybook/X{tail}"));
    }
}

#[test]
fn a_host_on_neither_list_is_refused() {
    assert_other_host("https://example.com/", "example.com");
}

// ---------------------------------------------------------------------------------------------
// Refused: each character D5 excludes, one case each, in the path, the query and the fragment
// ---------------------------------------------------------------------------------------------

macro_rules! excluded_character {
    ($($name:ident: $c:expr;)*) => {$(
        #[test]
        fn $name() {
            let c: char = $c;
            for link in [
                format!("https://learn.zybooks.com/zybook/X{c}y"),
                format!("https://learn.zybooks.com/zybook/X?k={c}"),
                format!("https://learn.zybooks.com/zybook/X#{c}"),
            ] {
                assert_not_secure(&link);
            }
        }
    )*};
}

excluded_character! {
    a_space_is_refused: ' ';
    a_tab_is_refused: '\t';
    a_nul_is_refused: '\0';
    an_escape_is_refused: '\u{1b}';
    a_delete_is_refused: '\u{7f}';
    a_double_quote_is_refused: '"';
    a_less_than_sign_is_refused: '<';
    a_greater_than_sign_is_refused: '>';
    a_backslash_is_refused: '\\';
    a_caret_is_refused: '^';
    a_backtick_is_refused: '`';
    an_opening_brace_is_refused: '{';
    a_pipe_is_refused: '|';
    a_closing_brace_is_refused: '}';
    an_opening_bracket_is_refused: '[';
    a_closing_bracket_is_refused: ']';
    a_non_ascii_letter_is_refused: '\u{e9}';
    a_line_separator_is_refused: '\u{2028}';
}

// ---------------------------------------------------------------------------------------------
// D6's matcher, with the relay's cases (spec §7; sources spec `:206-210`)
// ---------------------------------------------------------------------------------------------

#[test]
fn a_wildcard_matches_the_relays_subdomains() {
    for host in ["zyserver.zybooks.com", "learn.zybooks.com"] {
        assert!(links::host_matches("*.zybooks.com", host), "{host}");
    }
}

#[test]
fn a_wildcard_refuses_the_relays_look_alikes() {
    for host in ["zybooks.com.evil.example", "evilzybooks.com", "notzybooks.com"] {
        assert!(!links::host_matches("*.zybooks.com", host), "{host}");
    }
}

/// D6: `*.` and a domain match a strict subdomain, so a bare domain is not under its own wildcard
/// (plan §2, P17).
#[test]
fn a_wildcard_does_not_match_its_bare_domain() {
    assert!(!links::host_matches("*.zybooks.com", "zybooks.com"));
    assert!(!links::host_matches("*.vhlcentral.com", "vhlcentral.com"));
}

#[test]
fn an_exact_pattern_matches_that_host_alone() {
    assert!(links::host_matches("www.vhlcentral.com", "www.vhlcentral.com"));
    for host in [
        "m3a.vhlcentral.com",
        "vhlcentral.com",
        "x.www.vhlcentral.com",
        "www.vhlcentral.com.evil.example",
        "evilwww.vhlcentral.com",
    ] {
        assert!(!links::host_matches("www.vhlcentral.com", host), "{host}");
    }
}

// ---------------------------------------------------------------------------------------------
// D6's allow-list, by behaviour (plan §4 T1b). Each case holds under every U4 answer and after the
// fold into `sites.rs`; none reads the list. A host on neither list is above, with the refusals.
// ---------------------------------------------------------------------------------------------

#[test]
fn learn_zybooks_com_opens() {
    assert_opens("https://learn.zybooks.com/zybook/X");
}

#[test]
fn another_subdomain_of_zybooks_com_opens() {
    assert_opens("https://zyserver.zybooks.com/x");
}

#[test]
fn www_vhlcentral_com_opens() {
    assert_opens("https://www.vhlcentral.com/x");
}

#[test]
fn m3a_vhlcentral_com_opens() {
    assert_opens("https://m3a.vhlcentral.com/x");
}

#[test]
fn bare_zybooks_com_is_refused() {
    assert_other_host("https://zybooks.com/x", "zybooks.com");
}

#[test]
fn bare_vhlcentral_com_is_refused() {
    assert_other_host("https://vhlcentral.com/x", "vhlcentral.com");
}

#[test]
fn evilvhlcentral_com_is_refused() {
    assert_other_host("https://evilvhlcentral.com/x", "evilvhlcentral.com");
}

#[test]
fn vhlcentral_com_under_another_domain_is_refused() {
    assert_other_host("https://vhlcentral.com.evil.example/x", "vhlcentral.com.evil.example");
}

/// The host is what comes before the first `/`, `?` or `#`; an allowed host after an `@` in the
/// path, the query or the fragment is not the host.
#[test]
fn an_at_sign_past_the_authority_does_not_move_the_host() {
    for link in [
        "https://evil.example/@learn.zybooks.com",
        "https://evil.example?@learn.zybooks.com",
        "https://evil.example#@learn.zybooks.com",
    ] {
        assert_other_host(link, "evil.example");
    }
}

/// The one allow-list case that turns on U4 (plan §4 T1b and T2): a third subdomain of
/// `vhlcentral.com`. T0 had not answered U4 when T2 merged, so U4 takes its default (plan §4 T0,
/// "If T0 cannot answer"): D6's two exact VHL hosts, and this host is refused with sentence 1, so
/// the miss is visible (D2). If T0 finds VHL's dashboard host varies, `*.vhlcentral.com` joins the
/// list for opening only and this case becomes "opens", in a follow-up task on the lane (§4 T0).
#[test]
fn a_third_subdomain_of_vhlcentral_com_is_refused() {
    assert_other_host("https://m3b.vhlcentral.com/x", "m3b.vhlcentral.com");
}

// ---------------------------------------------------------------------------------------------
// The sentences (D10), the host rule alone (D5, D7), the host (D5) and the note's link (D1)
// ---------------------------------------------------------------------------------------------

/// The words are spec `:289-291`'s, in `links`. What holds whatever they say: the three differ, each
/// is one line, sentence 1 names the host, and none repeats an address. Sentence 2 keeps the words
/// spec §7 (`:450-451`) and the live proof's step 4 look for.
#[test]
fn the_three_sentences_differ_and_the_first_names_the_host() {
    let other = links::refused_other_host("example.com");
    assert!(other.contains("example.com"), "{other:?}");
    assert!(
        links::REFUSED_SCHOOL_UNKNOWN.contains("doesn't know your school's site"),
        "{:?}",
        links::REFUSED_SCHOOL_UNKNOWN
    );
    let all = [links::REFUSED_NOT_SECURE.to_string(), links::REFUSED_SCHOOL_UNKNOWN.to_string(), other];
    for (i, sentence) in all.iter().enumerate() {
        assert!(!sentence.trim().is_empty(), "sentence {i} is empty");
        assert!(!sentence.contains('\n') && !sentence.contains("https://"), "{sentence:?}");
        for later in &all[i + 1..] {
            assert_ne!(sentence, later);
        }
    }
}

#[test]
fn host_ok_is_the_host_rule_alone() {
    for host in [
        "learn.zybooks.com",
        "m3a.vhlcentral.com",
        SCHOOL,
        "a.b",
        "x-1.campus.example",
        "123.campus.example",
        "0x7f.campus.example",
    ] {
        assert!(links::host_ok(host), "{host}");
    }
    assert!(links::host_ok(&long_host(253)));
    for host in bad_hosts() {
        assert!(!links::host_ok(&host), "{host:?}");
    }
}

#[test]
fn host_of_gives_the_lowercased_host_of_a_good_link_and_nothing_for_a_bad_one() {
    assert_eq!(links::host_of("https://BlackBoard.Campus.Example:443/x?k=v#top").as_deref(), Some(SCHOOL));
    for link in ["http://learn.zybooks.com/x", "https://learn.zybooks.com@evil.example/", "https://1.2.3.4/", "javascript:alert(1)"] {
        assert_eq!(links::host_of(link), None, "{link:?}");
    }
}

fn meta(frontmatter: &str) -> Mapping {
    serde_yaml_ng::from_str(frontmatter).unwrap()
}

/// `link_of` reads; `verdict` judges. So any non-empty string is the note's link, and absent,
/// `null`, `""` and anything not a string are no link (D1).
#[test]
fn link_of_reads_a_non_empty_string_and_nothing_else() {
    let good = format!("title: \"Lab 5\"\nlink: \"{ZYBOOKS_SECTION}\"\n");
    assert_eq!(links::link_of(&meta(&good)).as_deref(), Some(ZYBOOKS_SECTION));
    assert_eq!(links::link_of(&meta("link: \"http://learn.zybooks.com/x\"\n")).as_deref(), Some("http://learn.zybooks.com/x"));
    for frontmatter in [
        "title: \"Lab 5\"\n",
        "link: null\n",
        "link:\n",
        "link: \"\"\n",
        "link: 7\n",
        "link: true\n",
        "link: [\"https://learn.zybooks.com/x\"]\n",
        "link: {to: \"https://learn.zybooks.com/x\"}\n",
    ] {
        assert_eq!(links::link_of(&meta(frontmatter)), None, "{frontmatter:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// The school's host, read (D6, D7, D10): `state/school-host.json` through `openable`
// ---------------------------------------------------------------------------------------------

/// What a vault with no readable school host answers for a link on the school's host: sentence 2
/// on the feed's note, sentence 1 on any other, and the homework sites still open.
fn assert_school_unknown(v: &Path, why: &str) {
    assert_eq!(links::school_host(v), None, "{why}");
    assert_eq!(
        links::openable(v, SCHOOL_LINK, FEED),
        Err(links::REFUSED_SCHOOL_UNKNOWN.to_string()),
        "{why}: the feed's note"
    );
    for created_by in [None, Some("zybooks"), Some("vhl")] {
        assert_eq!(
            links::openable(v, SCHOOL_LINK, created_by),
            Err(links::refused_other_host(SCHOOL)),
            "{why}: a {created_by:?} note"
        );
    }
    assert_eq!(links::openable(v, ZYBOOKS_SECTION, FEED), Ok(()), "{why}: the homework sites");
}

#[test]
fn with_no_school_host_file_the_feeds_note_gets_sentence_2_and_others_sentence_1() {
    let s = Scratch::new("school-none");
    assert_school_unknown(s.path(), "no file");
    assert!(state_entries(s.path()).is_empty(), "reading the school host writes nothing");
}

#[test]
fn a_malformed_school_host_file_reads_as_none_without_a_panic() {
    let cases: [(&str, &[u8]); 9] = [
        ("empty", b""),
        ("cut", b"{\"host\": "),
        ("bare-text", b"blackboard.campus.example\n"),
        ("list", b"[\"blackboard.campus.example\"]\n"),
        ("number", b"{\"host\": 7}\n"),
        ("null-host", b"{\"host\": null}\n"),
        ("no-host", b"{}\n"),
        ("null", b"null\n"),
        ("not-utf8", b"{\"host\": \"\xff\xfe\"}\n"),
    ];
    for (tag, bytes) in cases {
        let s = Scratch::new(&format!("school-malformed-{tag}"));
        school_file(s.path(), bytes);
        assert_school_unknown(s.path(), tag);
    }
}

/// A file naming a host D5 refuses is no school host, so it can widen nothing: not a wildcard,
/// not a host with a port or a path, not an address.
#[test]
fn a_school_host_that_fails_the_host_rule_reads_as_none() {
    for (i, host) in bad_hosts().iter().enumerate() {
        let s = Scratch::new(&format!("school-bad-{i}"));
        school_file(s.path(), school_bytes(host).as_bytes());
        assert_school_unknown(s.path(), host);
    }
}

#[test]
fn the_school_host_opens_exactly_and_a_sibling_does_not() {
    let s = Scratch::new("school-sibling");
    let v = s.path();
    school_file(v, school_bytes(SCHOOL).as_bytes());
    let sibling = "https://canvas.campus.example/courses/12/assignments/34";
    for created_by in SOURCES {
        assert_eq!(links::openable(v, SCHOOL_LINK, created_by), Ok(()), "a {created_by:?} note");
        assert_eq!(links::openable(v, "https://BLACKBOARD.campus.example/x", created_by), Ok(()), "lowercased");
        assert_eq!(links::openable(v, ZYBOOKS_SECTION, created_by), Ok(()), "the school host adds, never replaces");
        assert_eq!(
            links::openable(v, sibling, created_by),
            Err(links::refused_other_host("canvas.campus.example")),
            "a sibling of the school host, on a {created_by:?} note"
        );
    }
}

#[test]
fn neither_a_parent_nor_a_child_of_the_school_host_opens() {
    let s = Scratch::new("school-family");
    let v = s.path();
    school_file(v, school_bytes(SCHOOL).as_bytes());
    for (link, host) in [
        ("https://campus.example/x", "campus.example"),
        ("https://x.blackboard.campus.example/x", "x.blackboard.campus.example"),
    ] {
        for created_by in SOURCES {
            assert_eq!(
                links::openable(v, link, created_by),
                Err(links::refused_other_host(host)),
                "{link} on a {created_by:?} note"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The school's host, written (D7): `record_school_host`
// ---------------------------------------------------------------------------------------------

#[test]
fn record_school_host_writes_one_json_object_and_a_newline() {
    let s = Scratch::new("record-bytes");
    let v = s.path();
    assert!(links::record_school_host(v, SCHOOL).unwrap());
    let bytes = std::fs::read(v.join(SCHOOL_FILE)).unwrap();
    assert_eq!(bytes, b"{\"host\": \"blackboard.campus.example\"}\n");
    assert_eq!(bytes, school_bytes(SCHOOL).into_bytes(), "through `ledger::dumps_value`");
    assert_eq!(links::school_host(v).as_deref(), Some(SCHOOL), "the reader reads what the writer wrote");
}

#[test]
fn record_school_host_lowercases() {
    let s = Scratch::new("record-lower");
    assert!(links::record_school_host(s.path(), "BlackBoard.Campus.EXAMPLE").unwrap());
    assert_eq!(std::fs::read(s.path().join(SCHOOL_FILE)).unwrap(), b"{\"host\": \"blackboard.campus.example\"}\n");
}

#[test]
fn record_school_host_writes_nothing_for_a_host_that_fails_the_rule() {
    for (i, host) in bad_hosts().iter().enumerate() {
        let s = Scratch::new(&format!("record-bad-{i}"));
        let v = s.path();
        assert!(!links::record_school_host(v, host).unwrap(), "{host:?}");
        assert!(state_entries(v).is_empty(), "nothing written for {host:?}: {:?}", state_entries(v));
        let before = school_bytes(SCHOOL);
        school_file(v, before.as_bytes());
        assert!(!links::record_school_host(v, host).unwrap(), "{host:?}");
        assert_eq!(std::fs::read(v.join(SCHOOL_FILE)).unwrap(), before.as_bytes(), "the file left alone for {host:?}");
        assert_eq!(state_entries(v), ["school-host.json"]);
    }
}

#[test]
fn record_school_host_leaves_no_temp_file_behind() {
    let s = Scratch::new("record-temp");
    let v = s.path();
    assert!(links::record_school_host(v, SCHOOL).unwrap());
    assert_eq!(state_entries(v), ["school-host.json"], "a first write");
    assert!(links::record_school_host(v, SCHOOL).unwrap());
    assert_eq!(state_entries(v), ["school-host.json"], "a write over an existing file");
}

/// D7: a later feed on another host replaces the file; it is never deleted.
#[test]
fn a_later_school_host_replaces_the_file() {
    let s = Scratch::new("record-replace");
    let v = s.path();
    assert!(links::record_school_host(v, SCHOOL).unwrap());
    assert!(links::record_school_host(v, "canvas.campus.example").unwrap());
    assert_eq!(std::fs::read(v.join(SCHOOL_FILE)).unwrap(), b"{\"host\": \"canvas.campus.example\"}\n");
    assert_eq!(links::school_host(v).as_deref(), Some("canvas.campus.example"));
}

// ---------------------------------------------------------------------------------------------
// The lookup (D8): an id, never an address; `tasks/` and `archive/` only
// ---------------------------------------------------------------------------------------------

/// A vault with one note for each lookup case.
fn lookup_vault(tag: &str) -> Scratch {
    let s = Scratch::new(tag);
    let v = s.path();
    let task = |rel: &str, id: &str, status: &str, created_by: &str, link_line: &str| {
        note(v, rel, &format!("id: {id}\ntitle: \"Lab 5\"\nstatus: {status}\ncreated_by: {created_by}\n{link_line}"));
    };
    task("tasks/good.md", "task_00000000a1", "active", "zybooks", &format!("link: \"{ZYBOOKS_SECTION}\"\n"));
    task("archive/old.md", "task_00000000a2", "archived", "vhl", &format!("link: \"{VHL_M3A}\"\n"));
    task("tasks/done.md", "task_00000000a3", "done", "zybooks", &format!("link: \"{ZYBOOKS_SECTION}\"\n"));
    task("tasks/none.md", "task_00000000b1", "active", "zybooks", "");
    task("tasks/null.md", "task_00000000b2", "active", "zybooks", "link: null\n");
    task("tasks/empty.md", "task_00000000b3", "active", "zybooks", "link: \"\"\n");
    task("tasks/elsewhere.md", "task_00000000c1", "active", "zybooks", "link: \"https://example.com/x\"\n");
    task("tasks/plain.md", "task_00000000c2", "active", "zybooks", "link: \"http://learn.zybooks.com/x\"\n");
    task("tasks/feed.md", "task_00000000c3", "active", "blackboard", &format!("link: \"{SCHOOL_LINK}\"\n"));
    let good = format!("link: \"{ZYBOOKS_SECTION}\"\n");
    note(v, "approvals/card.md", &format!("id: appr_00000000d1\ntype: approval\nkind: task\nstatus: pending\n{good}"));
    note(v, "info/page.md", &format!("id: info_00000000d2\ntype: info\ntitle: \"Lab 5\"\n{good}"));
    note(v, "courses/cs-101.md", &format!("id: course_00000000d3\ntitle: \"CS 101\"\n{good}"));
    note(v, "commitments/class.md", &format!("id: cmt_00000000d4\ntitle: \"CS 101\"\n{good}"));
    note(v, "issues/broken.md", &format!("id: iss_00000000d5\ntype: issue\ntitle: \"Lab 5\"\n{good}"));
    note(v, "grades/cs-101.md", &format!("id: grade_00000000d6\ntype: grade\ntitle: \"CS 101\"\n{good}"));
    s
}

/// A refusal `task_link` gives before `verdict`. T2 words these; each is a sentence, and none
/// repeats an address.
fn lookup_refusal(v: &Path, id: &str) -> String {
    let refusal = links::task_link(v, id).expect_err(id);
    assert!(!refusal.trim().is_empty() && !refusal.contains("https://"), "{id}: {refusal:?}");
    refusal
}

#[test]
fn task_link_gives_a_good_link_in_tasks_exactly_as_stored() {
    let s = lookup_vault("lookup-tasks");
    assert_eq!(links::task_link(s.path(), "task_00000000a1"), Ok(ZYBOOKS_SECTION.to_string()));
}

#[test]
fn task_link_gives_a_good_link_in_archive() {
    let s = lookup_vault("lookup-archive");
    assert_eq!(links::task_link(s.path(), "task_00000000a2"), Ok(VHL_M3A.to_string()));
}

/// Spec §12: done and archived tasks open too (D8).
#[test]
fn task_link_gives_a_done_tasks_link() {
    let s = lookup_vault("lookup-done");
    assert_eq!(links::task_link(s.path(), "task_00000000a3"), Ok(ZYBOOKS_SECTION.to_string()));
}

#[test]
fn task_link_refuses_an_unknown_id() {
    let s = lookup_vault("lookup-unknown");
    let v = s.path();
    let unknown = lookup_refusal(v, "task_00000000ff");
    assert_ne!(unknown, lookup_refusal(v, "task_00000000b1"), "an unknown id is told apart from a task with no link");
}

/// Spec §3 row 10: the one argument is an id, looked up by exact key. A path, a stem, an address
/// or an id spelled another way finds nothing.
#[test]
fn task_link_takes_an_id_and_never_a_path() {
    let s = lookup_vault("lookup-path");
    let v = s.path();
    for id in [
        "tasks/good.md",
        "good",
        "good.md",
        "../tasks/good.md",
        "",
        ZYBOOKS_SECTION,
        "TASK_00000000A1",
        " task_00000000a1",
        "task_00000000a1 ",
    ] {
        assert!(links::task_link(v, id).is_err(), "{id:?}");
    }
}

#[test]
fn task_link_refuses_a_task_with_no_link() {
    let s = lookup_vault("lookup-none");
    lookup_refusal(s.path(), "task_00000000b1");
}

#[test]
fn task_link_reads_link_null_as_no_link() {
    let s = lookup_vault("lookup-null");
    let v = s.path();
    assert_eq!(lookup_refusal(v, "task_00000000b2"), lookup_refusal(v, "task_00000000b1"));
}

#[test]
fn task_link_reads_an_empty_link_as_no_link() {
    let s = lookup_vault("lookup-empty");
    let v = s.path();
    assert_eq!(lookup_refusal(v, "task_00000000b3"), lookup_refusal(v, "task_00000000b1"));
}

#[test]
fn task_link_refuses_a_note_in_approvals() {
    let s = lookup_vault("lookup-approvals");
    let v = s.path();
    let not_a_task = lookup_refusal(v, "appr_00000000d1");
    assert_ne!(not_a_task, lookup_refusal(v, "task_00000000b1"), "told apart from a task with no link");
    assert_ne!(not_a_task, lookup_refusal(v, "task_00000000ff"), "told apart from an unknown id");
}

/// Plan §2: the refusals before `verdict` are three, and a note outside `tasks/` and `archive/`
/// is one of them, whatever note folder it is in (`ids::NOTE_FOLDERS`, every one indexed).
#[test]
fn task_link_refuses_a_note_in_any_other_folder() {
    let s = lookup_vault("lookup-folders");
    let v = s.path();
    let not_a_task = lookup_refusal(v, "appr_00000000d1");
    for id in ["info_00000000d2", "course_00000000d3", "cmt_00000000d4", "iss_00000000d5", "grade_00000000d6"] {
        assert_eq!(lookup_refusal(v, id), not_a_task, "{id}");
    }
}

#[test]
fn task_link_refuses_a_refused_link_with_its_sentence() {
    let s = lookup_vault("lookup-refused");
    let v = s.path();
    assert_eq!(links::task_link(v, "task_00000000c1"), Err(links::refused_other_host("example.com")));
    assert_eq!(links::task_link(v, "task_00000000c2"), Err(links::REFUSED_NOT_SECURE.to_string()));
}

/// `task_link` runs `openable` with the note's own `created_by` and the vault's school host.
#[test]
fn task_link_reads_the_notes_source_and_the_school_host() {
    let s = lookup_vault("lookup-feed");
    let v = s.path();
    assert_eq!(links::task_link(v, "task_00000000c3"), Err(links::REFUSED_SCHOOL_UNKNOWN.to_string()));
    school_file(v, school_bytes(SCHOOL).as_bytes());
    assert_eq!(links::task_link(v, "task_00000000c3"), Ok(SCHOOL_LINK.to_string()));
}

/// Spec §4, the opener's row: the lookup writes nothing, no note, no journal, no state file.
#[test]
fn task_link_writes_nothing() {
    let s = lookup_vault("lookup-readonly");
    let v = s.path();
    let before = fingerprint(v);
    for id in [
        "task_00000000a1",
        "task_00000000a2",
        "task_00000000b1",
        "task_00000000c1",
        "task_00000000c3",
        "appr_00000000d1",
        "task_00000000ff",
    ] {
        let _ = links::task_link(v, id);
    }
    assert_eq!(fingerprint(v), before);
}

// ---------------------------------------------------------------------------------------------
// The source's guard (D4; plan P9, P11): judge once, and an edit not yet journaled survives
// ---------------------------------------------------------------------------------------------

/// The note the guard is asked about, and another beside it.
const NOTE: &str = "task_00000000e1";
const OTHER: &str = "task_00000000e2";
/// A source's actor (D4): `provenance::is_agent` reads it as an agent.
const SOURCE: &str = "agent:coursework.zybooks";
/// The link a source wrote, and a different one.
const FIRST: &str = ZYBOOKS_SECTION;
const SECOND: &str = "https://learn.zybooks.com/zybook/X/chapter/1/section/3";
/// Two moments, in order: the journal sorts by `ts`.
const EARLIER: &str = "2026-09-01T12:00:00.000Z";
const LATER: &str = "2026-09-01T12:00:01.000Z";

/// Appends one record about note `id`, shaped as `write` shapes its records.
fn record(v: &Path, ts: &str, actor: &str, op: &str, id: &str, field: Option<&str>, new: Json) {
    let mut spec = NewRecord::new(op, "tasks/lab-5.md", actor, "local-runner");
    spec.id = Some(id);
    spec.field = field;
    spec.new = new;
    spec.ts = Some(ts.to_string());
    spec.device = Some("test-desktop".to_string());
    let mut rec = make_record(spec).unwrap();
    Journal::new(v).append(&mut rec).unwrap();
}

fn set_link(v: &Path, ts: &str, actor: &str, id: &str, new: Json) {
    record(v, ts, actor, "set", id, Some("link"), new);
}

/// A `create` record as `write::create` makes it: the link inside `new`, and no `field` (P9).
fn created_with_link(v: &Path, ts: &str, id: &str, link: &str) {
    let new = json!({ "id": id, "title": "Lab 5", "status": "active", "created_by": "zybooks", "link": link });
    record(v, ts, SOURCE, "create", id, None, new);
}

/// The guard, on a fresh journal, for `NOTE` with this value on disk.
fn may_set(v: &Path, on_disk: Option<&Yaml>) -> bool {
    links::source_may_set_link(&mut Journal::new(v), NOTE, on_disk)
}

fn disk(link: &str) -> Yaml {
    Yaml::String(link.to_string())
}

#[test]
fn no_line_and_no_entry_may_set() {
    let s = Scratch::new("guard-empty");
    let v = s.path();
    assert!(may_set(v, None), "an empty journal");
    // A link record about another note, and a record about another field of this one, are not it.
    set_link(v, EARLIER, SOURCE, OTHER, json!(FIRST));
    record(v, LATER, HUMAN_ACTOR, "set", NOTE, Some("title"), json!("Lab 5b"));
    assert!(may_set(v, None));
}

#[test]
fn link_null_on_disk_may_set() {
    let s = Scratch::new("guard-null");
    assert!(may_set(s.path(), Some(&Yaml::Null)));
}

#[test]
fn an_empty_link_on_disk_may_set() {
    let s = Scratch::new("guard-blank");
    assert!(may_set(s.path(), Some(&disk(""))));
}

#[test]
fn the_disk_equal_to_the_journals_last_value_may_set() {
    let s = Scratch::new("guard-equal");
    let v = s.path();
    set_link(v, EARLIER, SOURCE, NOTE, json!(FIRST));
    assert!(may_set(v, Some(&disk(FIRST))));
}

#[test]
fn the_disk_differing_from_the_journals_last_value_may_not_set() {
    let s = Scratch::new("guard-differs");
    let v = s.path();
    set_link(v, EARLIER, SOURCE, NOTE, json!(FIRST));
    assert!(!may_set(v, Some(&disk(SECOND))), "an edit `rank` has not journaled yet is the student's");
}

/// D4: a link deleted by hand stays deleted. Absent, `null` and `""` are all none, and none is not
/// the value the journal last holds.
#[test]
fn a_link_deleted_by_hand_is_not_put_back() {
    let s = Scratch::new("guard-deleted");
    let v = s.path();
    set_link(v, EARLIER, SOURCE, NOTE, json!(FIRST));
    assert!(!may_set(v, None), "the line deleted");
    assert!(!may_set(v, Some(&Yaml::Null)), "cleared to null");
    assert!(!may_set(v, Some(&disk(""))), "cleared to an empty string");
}

/// No entry is none, so a link on disk the journal has never seen is a hand edit, even when another
/// note's journal holds that very link.
#[test]
fn a_link_added_by_hand_and_not_yet_journaled_is_left_alone() {
    let s = Scratch::new("guard-added");
    let v = s.path();
    set_link(v, EARLIER, SOURCE, OTHER, json!(SECOND));
    assert!(!may_set(v, Some(&disk(SECOND))));
}

#[test]
fn a_human_set_on_link_blocks_the_source() {
    for (i, human) in [HUMAN_ACTOR, LEGACY_HUMAN_ACTOR].into_iter().enumerate() {
        let s = Scratch::new(&format!("guard-human-{i}"));
        let v = s.path();
        set_link(v, EARLIER, SOURCE, NOTE, json!(FIRST));
        set_link(v, LATER, human, NOTE, json!(SECOND));
        assert!(!may_set(v, Some(&disk(SECOND))), "{human}: the disk is the last value, and a human set it");
    }
}

/// A deletion `rank` has journaled as the student's: none on disk equals none in the journal, and
/// the source still leaves it, because a human set it.
#[test]
fn a_human_deletion_on_record_blocks_the_source() {
    let s = Scratch::new("guard-human-deleted");
    let v = s.path();
    set_link(v, EARLIER, SOURCE, NOTE, json!(FIRST));
    set_link(v, LATER, HUMAN_ACTOR, NOTE, Json::Null);
    assert!(!may_set(v, None));
}

#[test]
fn a_human_set_stays_decisive_after_a_later_source_set() {
    let s = Scratch::new("guard-human-then-source");
    let v = s.path();
    set_link(v, EARLIER, HUMAN_ACTOR, NOTE, json!(FIRST));
    set_link(v, LATER, SOURCE, NOTE, json!(SECOND));
    assert!(!may_set(v, Some(&disk(SECOND))));
}

/// Judge once covers a human `create` that holds the link (`Journal::human_set`). `rank` journals a
/// note made by hand, or a copy of a source's note re-id'd by `ensure_ids`, as the student's
/// `create` with its whole frontmatter: that link is the student's, though no `set` follows it.
#[test]
fn a_human_create_holding_the_link_blocks_the_source() {
    for (i, human) in [HUMAN_ACTOR, LEGACY_HUMAN_ACTOR].into_iter().enumerate() {
        let s = Scratch::new(&format!("guard-human-create-{i}"));
        let v = s.path();
        record(v, EARLIER, human, "create", NOTE, None, json!({ "id": NOTE, "link": FIRST }));
        assert!(!may_set(v, Some(&disk(FIRST))), "{human}: the disk is the create's value, and a human made it");
    }
}

/// A human `create` without a `link` key decides nothing about the link, so an existing task made by
/// hand still gets its link backfilled (D4).
#[test]
fn a_human_create_without_a_link_leaves_the_link_to_the_source() {
    let s = Scratch::new("guard-human-create-no-link");
    let v = s.path();
    record(v, EARLIER, HUMAN_ACTOR, "create", NOTE, None, json!({ "id": NOTE, "title": "Lab 5" }));
    assert!(may_set(v, None));
}

/// P11: a note with no valid id gets no link backfill. Without the check, an empty journal and no
/// link on disk would compare equal and let the source write.
#[test]
fn an_invalid_id_may_not_set() {
    let s = Scratch::new("guard-bad-id");
    for id in ["", "lab-5", "task_1", "TASK_00000000E1"] {
        assert!(!links::source_may_set_link(&mut Journal::new(s.path()), id, None), "{id:?}");
    }
}

/// P9: the note was created with its link and never set since, so its only record of the link is
/// inside the `create` record's `new`.
#[test]
fn a_note_created_with_a_link_and_never_set_since_may_set() {
    let s = Scratch::new("guard-created");
    let v = s.path();
    created_with_link(v, EARLIER, NOTE, FIRST);
    assert!(may_set(v, Some(&disk(FIRST))), "the create record holds the last value");
    assert!(!may_set(v, Some(&disk(SECOND))), "and a hand edit since is still the student's");
}

/// P9 through the real write path: `write::create` as a source, then the guard on what it wrote.
#[test]
fn a_note_created_through_write_with_a_link_may_set() {
    let s = Scratch::new("guard-created-write");
    let v = s.path();
    let text = format!(
        "---\ntitle: \"Lab 5\"\nstatus: active\ncreated_by: zybooks\nsource_uid: \"zybooks:X:1\"\nlink: \"{FIRST}\"\n---\n\nBody.\n"
    );
    let ctx = WriteContext::new(SOURCE, "local-runner");
    let path = write::create(v, "tasks/lab-5.md", &text, &ctx, &mut Journal::new(v), None).unwrap();
    let meta = ids::read_meta(&path).unwrap();
    let id = yaml::get(&meta, "id").and_then(yaml::text).unwrap();
    let mut journal = Journal::new(v);
    assert!(journal.records_for(&id, Some("link")).is_empty(), "the premise of P9: a create record has no `field`");
    assert!(links::source_may_set_link(&mut journal, &id, yaml::get(&meta, "link")));
}

#[test]
fn the_last_value_is_the_latest_record() {
    let s = Scratch::new("guard-latest");
    let v = s.path();
    created_with_link(v, EARLIER, NOTE, FIRST);
    set_link(v, LATER, SOURCE, NOTE, json!(SECOND));
    assert!(may_set(v, Some(&disk(SECOND))));
    assert!(!may_set(v, Some(&disk(FIRST))));
}

// ---------------------------------------------------------------------------------------------
// The line on create (D1; plan P12): before any placeholder is filled
// ---------------------------------------------------------------------------------------------

/// A source's template, its placeholders not yet filled, as `with_link_line` sees it (P12).
const TEMPLATE: &str = "---\ntitle: {title}\nstatus: active\ncreated_by: {created_by}\nsource_uid: {uid}\n---\n\n{body}\n";

#[test]
fn with_link_line_and_no_link_gives_the_templates_bytes() {
    assert_eq!(links::with_link_line(TEMPLATE, None), TEMPLATE);
    for template in [
        ingest::NOTE_TEMPLATE,
        ingest::IMPORTED_PAST_TEMPLATE,
        ingest::IMPORTED_DONE_TEMPLATE,
        coursework::IMPORTED_DONE_TEMPLATE,
    ] {
        assert_eq!(links::with_link_line(template, None), template);
    }
}

#[test]
fn with_link_line_adds_one_link_line_before_the_closing_marker() {
    assert_eq!(
        links::with_link_line(TEMPLATE, Some(ZYBOOKS_SECTION)),
        "---\ntitle: {title}\nstatus: active\ncreated_by: {created_by}\nsource_uid: {uid}\n\
         link: \"https://learn.zybooks.com/zybook/X/chapter/1/section/2\"\n---\n\n{body}\n"
    );
    // Quoted by `write::to_literal`, the rule backfill uses, so a link reads the same either way.
    let quoted = write::to_literal(&Yaml::String(VHL_M3A.to_string()));
    assert_eq!(quoted, format!("\"{VHL_M3A}\""));
    let feed = links::with_link_line(ingest::NOTE_TEMPLATE, Some(VHL_M3A));
    let expected = ingest::NOTE_TEMPLATE.replacen("\n---\n\n{body}", &format!("\nlink: {quoted}\n---\n\n{{body}}"), 1);
    assert_eq!(feed, expected);
    assert_eq!(feed.matches("\nlink: ").count(), 1);
}

/// A link that fails D5 is not written (D2): not a placeholder, not a second line, not a quote.
#[test]
fn with_link_line_and_a_link_that_fails_the_form_gives_the_templates_bytes() {
    for link in [
        "",
        "https://",
        "http://learn.zybooks.com/x",
        "javascript:alert(1)",
        "https://learn.zybooks.com/{title}",
        "https://learn.zybooks.com/x\nstatus: done",
        "https://learn.zybooks.com/x\"\nstatus: done",
        "https://learn.zybooks.com/x\r\n---",
    ] {
        assert_eq!(links::with_link_line(TEMPLATE, Some(link)), TEMPLATE, "{link:?}");
    }
}

/// D6 is decided at the click, not at create: a feed's link is written before its school host is
/// known, and a VHL host the list lacks still gets its link (D2), so Details can say why.
#[test]
fn with_link_line_writes_a_link_that_passes_the_form_on_any_host() {
    let got = links::with_link_line(TEMPLATE, Some(SCHOOL_LINK));
    assert!(got.ends_with(&format!("\nlink: \"{SCHOOL_LINK}\"\n---\n\n{{body}}\n")), "{got}");
}
