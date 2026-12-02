//! The site table's contract test (v0.4.4 T2a: spec `docs/specs/2026-12-01-sources-in-the-console-design.md`
//! D2, plan `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md` T2a).
//!
//! `engine/src/sites.rs` is the list of hosts a password may be sent to, and from v0.4.4 the run holds
//! VHL's sign-in to it (D2.1). So adding a row with a login, changing a row's login, or adding or
//! changing a host on a row with a login is Contract (D2, ruling 1), and this file fails on each of
//! them. `sites.rs` stays off CLAUDE.md's contract list, so a Lane row (no login, nothing kept on the
//! computer) needs no `contract-engineer`; this file is on it (the spec's Q1, answered 2026-12-02), so a
//! Contract change cannot pass without a contract-list diff.
//!
//! The host grammar, the matching cases and the one-URL rule are the relay's own
//! (`docs/specs/2026-09-17-c5-relay-fetch-design.md` §3), so the relay's allow-list test can be this one
//! when the relay is built.
//!
//! The readers, `coursework.rs` and the setup wizard are read as text, the way
//! `mailreconcile::rules`' `feed_creators_hold_the_feeds_and_nothing_else` reads the parsers: the
//! strings checked there are written by code that does not read the table (D1.1). Nothing here reads a
//! credential store, opens a socket or writes a file.

use std::collections::BTreeSet;
use std::path::Path;

use knowlu_engine::sites::{host_matches, site, url_allowed, valid_host_pattern, Reader, Site, SITES};
use regex::Regex;

/// Every row with a login, in table order: its id, its exact host patterns, and the labels of its
/// username and password fields. The hosts are the relay's two rows exactly (C5 §3); the labels are the
/// wizard's (`app/static/js/wizard.js`, its two login panels).
const LOGIN_ROWS: &[(&str, &[&str], &str, &str)] = &[
    ("zybooks", &["*.zybooks.com"], "zyBooks email", "zyBooks password"),
    ("vhl", &["www.vhlcentral.com", "m3a.vhlcentral.com"], "VHL email", "VHL password"),
];

/// The reader's name, for messages. The match is exhaustive on purpose: a third reader does not
/// compile here (D1.4, the readers are a closed set).
fn reader_name(reader: &Reader) -> &'static str {
    match reader {
        Reader::Zybooks => "Zybooks",
        Reader::Vhl => "Vhl",
    }
}

/// The reader's own source file, by its path for messages and its text. Read at compile time, so an
/// edit to the reader rebuilds this test.
fn reader_source(reader: &Reader) -> (&'static str, &'static str) {
    match reader {
        Reader::Zybooks => ("engine/src/zybooks.rs", include_str!("../src/zybooks.rs")),
        Reader::Vhl => ("engine/src/vhl.rs", include_str!("../src/vhl.rs")),
    }
}

/// `source` up to its `#[cfg(test)] mod tests`: the code that ships, not the inputs its tests make up.
fn shipped<'a>(name: &str, source: &'a str) -> &'a str {
    const MARK: &str = "#[cfg(test)]";
    let at = source
        .match_indices(MARK)
        .map(|(at, _)| at)
        .find(|&at| source[at + MARK.len()..].trim_start().starts_with("mod tests {"))
        .unwrap_or_else(|| panic!("{name}: no `#[cfg(test)] mod tests` to stop at"));
    &source[..at]
}

/// The one row the reader `which` reads.
fn reader_row(which: fn(&Reader) -> bool, name: &str) -> &'static Site {
    let rows: Vec<&'static Site> = SITES.iter().filter(|row| row.reader.as_ref().is_some_and(which)).collect();
    assert_eq!(rows.len(), 1, "exactly one row is read by the {name} reader");
    rows[0]
}

/// Every capture of `pattern`'s first group in `text`.
fn captures<'a>(pattern: &str, text: &'a str) -> Vec<&'a str> {
    let re = Regex::new(pattern).expect("a valid pattern");
    re.captures_iter(text).map(|caps| caps.get(1).expect("group 1").as_str()).collect()
}

/// D2: every row with a login, in table order, with its exact hosts and its login labels, as a
/// literal list. Adding a row with a login, changing a login, or adding or changing a host on a login
/// row fails here; each is Contract (D2, ruling 1), and the diff to `LOGIN_ROWS` is how a review sees it.
#[test]
fn the_rows_with_a_login_are_exactly_these_with_these_hosts_and_labels() {
    let rows: Vec<(&str, &[&str], &str, &str)> = SITES
        .iter()
        .filter_map(|row| row.login.as_ref().map(|login| (row.id, row.hosts, login.user_label, login.pass_label)))
        .collect();
    assert_eq!(
        rows, LOGIN_ROWS,
        "a row with a login, its login or its hosts changed: that is Contract (spec D2, ruling 1); \
         change LOGIN_ROWS here, through contract-engineer"
    );
}

/// D2 and the relay's grammar (C5 §3): a host pattern is lowercase ASCII and is either an exact host
/// or `*.` followed by a domain of at least two labels. It never holds a bare `*`, another wildcard
/// form, a scheme, a path or a port. Every row's every pattern follows it, login or not.
#[test]
fn a_host_pattern_is_an_exact_host_or_a_wildcard_over_two_labels() {
    for pattern in ["*.zybooks.com", "www.vhlcentral.com", "m3a.vhlcentral.com"] {
        assert!(valid_host_pattern(pattern), "{pattern:?} is a valid pattern");
    }
    for (pattern, why) in [
        ("", "empty"),
        ("*", "a bare wildcard"),
        ("*.", "a wildcard over nothing"),
        ("*.com", "a wildcard over one label"),
        ("*zybooks.com", "a wildcard with no dot after it"),
        ("a.*.zybooks.com", "a wildcard after the front"),
        ("*.*.zybooks.com", "two wildcards"),
        ("https://www.vhlcentral.com", "a scheme"),
        ("www.vhlcentral.com/", "a path"),
        ("www.vhlcentral.com/user_session", "a path"),
        ("www.vhlcentral.com:443", "a port"),
        ("*.zybooks.com:443", "a port"),
        ("WWW.vhlcentral.com", "not lowercase"),
        ("www.vhlcentr\u{430}l.com", "not ASCII"),
    ] {
        assert!(!valid_host_pattern(pattern), "{pattern:?} must be refused: {why}");
    }
    for row in SITES {
        for pattern in row.hosts {
            assert!(valid_host_pattern(pattern), "row {}: {pattern:?} is not a valid host pattern", row.id);
        }
    }
}

/// The relay's matching rule (C5 §3, rule 4) and its own cases: an exact pattern matches only the same
/// host; `*.d` matches `d` and any host ending in `.d`, and nothing that merely contains `d`.
#[test]
fn a_pattern_matches_as_the_relays_rule_says() {
    for (pattern, host) in [
        ("*.zybooks.com", "zyserver.zybooks.com"),
        ("*.zybooks.com", "learn.zybooks.com"),
        ("*.zybooks.com", "zybooks.com"),
        ("*.zybooks.com", "a.b.zybooks.com"),
        ("www.vhlcentral.com", "www.vhlcentral.com"),
        ("m3a.vhlcentral.com", "m3a.vhlcentral.com"),
    ] {
        assert!(host_matches(pattern, host), "{pattern:?} matches {host:?}");
    }
    for (pattern, host) in [
        ("*.zybooks.com", "zybooks.com.evil.example"),
        ("*.zybooks.com", "evilzybooks.com"),
        ("*.zybooks.com", "notzybooks.com"),
        ("www.vhlcentral.com", "m3a.vhlcentral.com"),
        ("www.vhlcentral.com", "vhlcentral.com"),
        ("www.vhlcentral.com", "x.www.vhlcentral.com"),
        ("www.vhlcentral.com", "www.vhlcentral.com.evil.example"),
    ] {
        assert!(!host_matches(pattern, host), "{pattern:?} must not match {host:?}");
    }
}

/// D2.1, the relay's rule for one URL (C5 §3, rules 1 to 4): it parses, the scheme is `https`, the port
/// is absent or 443, there is no userinfo, the host is not an IP literal and is plain ASCII, and the
/// lowercased host matches a pattern of that row. VHL's default base is allowed, with `:443` too.
#[test]
fn url_allowed_is_the_relays_rule_for_one_url() {
    let vhl = site("vhl").expect("the vhl row");
    let zybooks = site("zybooks").expect("the zybooks row");
    for url in [
        "https://www.vhlcentral.com",
        "https://www.vhlcentral.com/",
        "https://www.vhlcentral.com:443",
        "https://www.vhlcentral.com:443/",
        "https://m3a.vhlcentral.com/",
        "https://WWW.VHLCENTRAL.COM/",
    ] {
        assert!(url_allowed(vhl, url), "{url:?} is allowed for vhl");
    }
    for (url, why) in [
        ("http://www.vhlcentral.com", "not https"),
        ("http://www.vhlcentral.com:443/", "not https"),
        ("www.vhlcentral.com", "no scheme"),
        ("", "not a URL"),
        ("https://", "no host"),
        ("https://www.vhlcentral.com:8443/", "a port other than 443"),
        ("https://www.vhlcentral.com:80/", "a port other than 443"),
        ("https://x@www.vhlcentral.com/", "userinfo"),
        ("https://x:y@www.vhlcentral.com/", "userinfo"),
        ("https://x@evil.example@www.vhlcentral.com/", "userinfo"),
        ("https://192.0.2.10/", "an IP literal"),
        ("https://[2001:db8::1]/", "an IP literal"),
        ("https://www.vhlcentr\u{430}l.com/", "a host that is not ASCII"),
        ("https://evilvhlcentral.com/", "a host that only contains the domain"),
        ("https://www.vhlcentral.com.evil.example/", "a host under another domain"),
    ] {
        assert!(!url_allowed(vhl, url), "{url:?} must be refused for vhl: {why}");
    }
    // Under a wildcard, each of these hosts would match `*.zybooks.com`: the rest of the rule refuses them.
    for (url, why) in [
        ("https://x@evil.example@zybooks.com/", "userinfo (the relay's own example)"),
        ("https://x@zyserver.zybooks.com/", "userinfo"),
        ("https://\u{fc}.zybooks.com/", "a host that is not ASCII"),
        ("http://zyserver.zybooks.com/v1", "not https"),
        ("https://zyserver.zybooks.com:8443/v1", "a port other than 443"),
    ] {
        assert!(!url_allowed(zybooks, url), "{url:?} must be refused for zybooks: {why}");
    }
    // A URL is checked against its own row's patterns, never another row's.
    assert!(!url_allowed(vhl, knowlu_engine::zybooks::SIGNIN_URL), "a zyBooks host is not VHL's");
    assert!(!url_allowed(zybooks, "https://www.vhlcentral.com"), "a VHL host is not zyBooks'");
}

/// D2.1 (plan §10, item 4): `url_allowed` refuses an IP literal by its own rule, not because no pattern
/// happens to match one. This row is made up for the test and names IP literals as exact patterns, which
/// the matcher alone would let through.
#[test]
fn url_allowed_refuses_an_ip_literal_even_where_a_pattern_names_it() {
    let row = Site {
        id: "loopback",
        name: "Loopback",
        logo: "",
        hosts: &["127.0.0.1", "[::1]"],
        login: None,
        reader: None,
        mapping_field: "",
        redact_allow: &[],
        config_defaults: &[],
        ignore_seed: None,
        always_stepped: false,
        feed_owns_notes: false,
        routes: &[],
    };
    assert!(host_matches("127.0.0.1", "127.0.0.1"), "the matcher alone would let it through");
    for url in ["https://127.0.0.1/", "https://127.0.0.1:443/", "https://[::1]/"] {
        assert!(!url_allowed(&row, url), "{url:?} is an IP literal and must be refused");
    }
}

/// D2: each `id` is lowercase ASCII letters and digits, unique, and never `session`, so every name
/// derived from it (D1.1) is legal and no row can derive the session's credential target (D3.3).
#[test]
fn every_id_is_lowercase_letters_and_digits_unique_and_never_session() {
    let mut seen = BTreeSet::new();
    for row in SITES {
        assert!(
            !row.id.is_empty() && row.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
            "{:?} is not lowercase ASCII letters and digits",
            row.id
        );
        assert_ne!(row.id, "session", "no row may derive the session's credential target");
        assert!(seen.insert(row.id), "{:?} is the id of two rows", row.id);
    }
}

/// D1.4: the rows with a reader are exactly `zybooks` and `vhl`, each with its own reader. A third
/// fails here on purpose: no third password reader of this kind is written; the relay comes first.
#[test]
fn the_rows_with_a_reader_are_exactly_zybooks_and_vhl() {
    let read: Vec<(&str, &str)> =
        SITES.iter().filter_map(|row| row.reader.as_ref().map(|reader| (row.id, reader_name(reader)))).collect();
    assert_eq!(read, [("zybooks", "Zybooks"), ("vhl", "Vhl")], "the readers are a closed set (spec D1.4)");
}

/// D1.1: the strings a reader writes on each item are not produced from the table, so they are held
/// to it here. Each reader row's `id` is its parser's `created_by` literal and the prefix of every uid
/// it formats (an item's and a completion's), read from the reader's shipped code.
#[test]
fn each_reader_rows_id_is_its_parsers_created_by_and_uid_prefix() {
    for row in SITES {
        let Some(reader) = row.reader.as_ref() else { continue };
        let (file, text) = reader_source(reader);
        let code = shipped(file, text);
        let created_by = captures(r#"created_by: "([^"]*)""#, code);
        assert!(!created_by.is_empty(), "{file} writes no created_by literal");
        for value in created_by {
            assert_eq!(value, row.id, "{file} writes created_by {value:?}; its row is {:?}", row.id);
        }
        let uids = captures(r#"uid: format!\("([^"]*)""#, code);
        assert!(!uids.is_empty(), "{file} formats no uid");
        for uid in uids {
            assert!(uid.starts_with(&format!("{}:", row.id)), "{file} formats uid {uid:?}; its row is {:?}", row.id);
        }
    }
}

/// D2: every host the readers send to, as written in code, is allowed by its row: zyBooks' `SIGNIN_URL`
/// and `BASE`, and VHL's default base wherever `coursework.rs` reads `base_url`. VHL's dashboard link
/// comes from the page itself, so it is not in code to check. Every URL literal in a reader's shipped
/// code is held too (today, zyBooks' two constants and the Origin and Referer it sends), so a new
/// request URL written there cannot leave its row.
#[test]
fn every_host_the_readers_call_in_code_is_allowed_by_its_row() {
    let zybooks = reader_row(|reader| matches!(reader, Reader::Zybooks), "zyBooks");
    for url in [knowlu_engine::zybooks::SIGNIN_URL, knowlu_engine::zybooks::BASE] {
        assert!(url_allowed(zybooks, url), "zyBooks calls {url:?}, which its row does not allow");
    }
    let vhl = reader_row(|reader| matches!(reader, Reader::Vhl), "VHL");
    let coursework = shipped("engine/src/coursework.rs", include_str!("../src/coursework.rs"));
    let defaults = captures(r#""base_url",\s*"([^"]*)""#, coursework);
    assert!(!defaults.is_empty(), "engine/src/coursework.rs reads base_url with no default VHL base");
    for base in defaults {
        assert!(url_allowed(vhl, base), "VHL's default base {base:?} is not allowed by its row");
    }
    for row in SITES {
        let Some(reader) = row.reader.as_ref() else { continue };
        let (file, text) = reader_source(reader);
        for url in captures(r#""(https?://[^"]*)""#, shipped(file, text)) {
            assert!(url_allowed(row, url), "{file} names {url:?}, which row {:?} does not allow", row.id);
        }
    }
}

/// D1.5: every site the setup wizard offers is a row with a login. The wizard is read as text: each
/// password field in its markup, and the source its own `storeCredentials` saves that field under (the
/// `source` `store_credentials` derives the credential target from). A password field is found in any
/// case and with any quoting (`type="password"`, `type='password'`, escaped inside a JS string, or bare),
/// so a field written another way cannot slip past. Every save triple names a row with a login too.
#[test]
fn every_site_the_wizard_offers_is_a_row_with_a_login() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("app").join("static").join("js").join("wizard.js");
    let wizard = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    let inputs = Regex::new(r"(?i)<input\b[^>]*>").expect("a valid pattern");
    let password = Regex::new(r#"(?i)\btype\s*=\s*\\?["']?password\b"#).expect("a valid pattern");
    let mut offered = Vec::new();
    for tag in inputs.find_iter(&wizard).map(|m| m.as_str()).filter(|tag| password.is_match(tag)) {
        let pass = captures(r#"\sid=["']([^"']+)["']"#, tag)
            .first()
            .copied()
            .unwrap_or_else(|| panic!("a password field with no id: {tag}"));
        // The wizard's own `[source, user field, password field]` triple for this password field.
        let saved = Regex::new(&format!(r#"\["([^"]+)", "([^"]+)", "{}"\]"#, regex::escape(pass)))
            .expect("a valid pattern");
        let caps = saved.captures(&wizard).unwrap_or_else(|| panic!("wizard.js saves {pass} under no source"));
        let (source, user) = (caps.get(1).expect("group 1").as_str(), caps.get(2).expect("group 2").as_str());
        assert!(
            wizard.contains(&format!("id=\"{user}\"")),
            "wizard.js saves {source} from {user}, which is not in its markup"
        );
        offered.push(source);
    }
    assert!(!offered.is_empty(), "wizard.js offers no login; this test no longer reads it");
    // Every `[source, user field, password field]` triple the wizard saves, whether or not its fields
    // were found in the markup above. A list of three element ids (`["wiz-tz", "wiz-slot1", "wiz-slot2"]`)
    // is not a save: no site id starts with `wiz-`, since an id is lowercase letters and digits (D2).
    let saves: Vec<&str> =
        captures(r#"\[\s*["']([^"']+)["']\s*,\s*["']wiz-[^"']+["']\s*,\s*["']wiz-[^"']+["']\s*\]"#, &wizard)
            .into_iter()
            .filter(|source| !source.starts_with("wiz-"))
            .collect();
    assert!(!saves.is_empty(), "wizard.js saves no login; this test no longer reads it");
    offered.extend(saves);
    for source in offered {
        let row = SITES.iter().find(|row| row.id == source);
        assert!(
            row.is_some_and(|row| row.login.is_some()),
            "the wizard offers {source:?}, which is not a row with a login (spec D1.5)"
        );
    }
}
