//! The site table: the homework sites Knowlu reads, one row each (v0.4.4 spec
//! `docs/specs/2026-12-01-sources-in-the-console-design.md`, D1 and D2).
//!
//! Every other name for a site derives from its row's `id` (D1.1). A row's `hosts` are the hosts a
//! password may be sent to: compiled in, so nothing a vault holds can widen them (D1). Adding or
//! changing a row with a login, or a host on one, is Contract (D2, ruling 1), and
//! `engine/tests/site_table.rs`, on the contract list, fails on each; this module stays off the list so
//! a Lane row needs no `contract-engineer`.
//!
//! The host grammar and the one-URL rule (`url_allowed`) are the relay's own
//! (`docs/specs/2026-09-17-c5-relay-fetch-design.md` §3).

use crate::coursework::{REDACT_ALLOW_VHL, REDACT_ALLOW_ZYBOOKS};

/// One homework site.
#[derive(Debug, Clone, Copy)]
pub struct Site {
    /// The one string every other name derives from: config key, credential-target suffix, run step,
    /// warning prefix, name on the wire (D1.1). Lowercase ASCII letters and digits, never `session`.
    pub id: &'static str,
    /// What a student reads: Settings, the class page, the heads-up's sentence.
    pub name: &'static str,
    /// The logo's path under the app's static folder.
    pub logo: &'static str,
    /// Host patterns, as D2's grammar writes them (`valid_host_pattern`).
    pub hosts: &'static [&'static str],
    /// The login a student saves for this site, or `None` for a row with no login of its own.
    pub login: Option<Login>,
    /// The reader that signs in from this computer, or `None` for a row read only by a later route.
    pub reader: Option<Reader>,
    /// The config key that maps the site's codes to courses: `courses` or `sections`.
    pub mapping_field: &'static str,
    /// The keys of the site's config block that may travel to `/ingest-coursework` (`redact`).
    pub redact_allow: &'static [&'static str],
    /// The block's default lines, relative to its child indent, with no `'\n'` (`config_block`).
    pub config_defaults: &'static [&'static str],
    /// What setup seeds the block's `ignore:` list with; `None`: the block has no `ignore:` line.
    pub ignore_seed: Option<&'static [&'static str]>,
    /// The run records a step for this site whether or not its block is enabled.
    pub always_stepped: bool,
    /// The site's reader writes notes that mail reconcile treats as a feed's (`mailreconcile::rules::FEEDS`).
    pub feed_owns_notes: bool,
    /// What a route carries for this site (roadmap 5.3 B); empty for both rows in v0.4.4.
    pub routes: &'static [Route],
}

/// A login's two field labels, as the wizard and Settings show them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Login {
    pub user_label: &'static str,
    pub pass_label: &'static str,
}

/// The two readers that sign in from this computer. A closed set (D1.4): no third is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    Zybooks,
    Vhl,
}

/// A route a site's data arrives by: its name and its cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub name: &'static str,
    pub cover: &'static str,
}

/// zyBooks' block defaults, byte for byte as setup writes them today.
const ZYBOOKS_DEFAULTS: &[&str] = &[
    "categories:",
    "  HW: hw",
    "  Lab: lab",
    "  Project: project",
    "effort:",
    "  minutes_per_section: 6",
    "  floors:",
    "    hw: 0.25",
    "    lab: 0.5",
    "    project: 1.0",
    "importance:",
    "  hw: 2",
    "  lab: 2",
    "  project: 2",
];

/// Every site, in table order.
pub static SITES: &[Site] = &[
    Site {
        id: "zybooks",
        name: "zyBooks",
        logo: "logos/zybooks.svg",
        hosts: &["*.zybooks.com"],
        login: Some(Login { user_label: "zyBooks email", pass_label: "zyBooks password" }),
        reader: Some(Reader::Zybooks),
        mapping_field: "courses",
        redact_allow: &REDACT_ALLOW_ZYBOOKS,
        config_defaults: ZYBOOKS_DEFAULTS,
        ignore_seed: Some(&["HowToUseZyBooks2"]),
        always_stepped: true,
        feed_owns_notes: true,
        routes: &[],
    },
    Site {
        id: "vhl",
        name: "VHL",
        logo: "logos/vhl.svg",
        hosts: &["www.vhlcentral.com", "m3a.vhlcentral.com"],
        login: Some(Login { user_label: "VHL email", pass_label: "VHL password" }),
        reader: Some(Reader::Vhl),
        mapping_field: "sections",
        redact_allow: &REDACT_ALLOW_VHL,
        config_defaults: &["importance: 3"],
        ignore_seed: None,
        always_stepped: true,
        feed_owns_notes: true,
        routes: &[],
    },
];

/// The row whose `id` is `id`.
pub fn site(id: &str) -> Option<&'static Site> {
    SITES.iter().find(|row| row.id == id)
}

/// D2's grammar (the relay's, C5 §3): a pattern is lowercase ASCII and is either an exact host or `*.`
/// followed by a domain of at least two labels. Each label is letters, digits and inner hyphens. So it
/// never holds a bare `*`, another wildcard form, a scheme, a path or a port.
pub fn valid_host_pattern(pattern: &str) -> bool {
    let (domain, min_labels) = match pattern.strip_prefix("*.") {
        Some(domain) => (domain, 2),
        None => (pattern, 1),
    };
    let labels: Vec<&str> = domain.split('.').collect();
    labels.len() >= min_labels && labels.iter().all(|label| valid_label(label))
}

/// One label of a host name: lowercase ASCII letters, digits and hyphens, not starting or ending in one.
fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The relay's matching rule (C5 §3, rule 4): an exact pattern matches only the same host; `*.d`
/// matches `d` and any host ending in `.d`. `host` is already lowercased.
pub fn host_matches(pattern: &str, host: &str) -> bool {
    match pattern.strip_prefix("*.") {
        Some(domain) => host == domain || host.strip_suffix(domain).is_some_and(|head| head.ends_with('.')),
        None => host == pattern,
    }
}

/// D2.1, the relay's rule for one URL (C5 §3, rules 1 to 4), whole: the URL parses; the scheme is
/// `https`; the port is absent or written `:443`; there is no userinfo; the host is plain ASCII and not
/// an IP literal; and the host, lowercased and with one trailing `.` stripped, matches a pattern of
/// `site`'s own row.
pub fn url_allowed(site: &Site, url: &str) -> bool {
    let Ok(uri) = url.parse::<ureq::http::Uri>() else { return false };
    if uri.scheme_str() != Some("https") {
        return false;
    }
    let Some(authority) = uri.authority() else { return false };
    let whole = authority.as_str();
    if whole.contains('@') {
        return false;
    }
    let host = authority.host();
    // What follows the host: nothing, or exactly `:443` (no empty port, no `:0443`).
    if !matches!(&whole[host.len()..], "" | ":443") {
        return false;
    }
    if host.is_empty() || !host.is_ascii() {
        return false;
    }
    let host = host.to_ascii_lowercase();
    let host = host.strip_suffix('.').unwrap_or(&host);
    if is_ip_literal(host) {
        return false;
    }
    site.hosts.iter().any(|pattern| host_matches(pattern, host))
}

/// An IPv6 literal (bracketed), or a host that ends in a number, which a URL parser reads as IPv4
/// however it is spelled (`127.0.0.1`, `127.1`, `0x7f.1`).
fn is_ip_literal(host: &str) -> bool {
    if host.starts_with('[') {
        return true;
    }
    let last = host.rsplit('.').next().unwrap_or(host);
    let hex = last.strip_prefix("0x").or_else(|| last.strip_prefix("0X"));
    (!last.is_empty() && last.bytes().all(|b| b.is_ascii_digit()))
        || hex.is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// D9.2's two lines, written once above a new vault's `coursework:` block by setup and by Add. They
/// describe the store without naming Windows (ledger row 08:48, round 5 (2)).
pub const CONFIG_COMMENT: &str = "# Passwords are NOT here. They live in your operating system's credential store under\n\
                                  # the credential_target names below.\n";

/// One mapping in a block's mapping field: the site's code, the course it maps to, and its label.
pub struct MapEntry<'a> {
    pub key: &'a str,
    pub course: &'a str,
    pub label: &'a str,
}

/// The field names a block's refusals use, as setup's scaffold has always named them. They are
/// messages, not table data, so they live here and not in a `Site` field.
struct FieldWords {
    target: &'static str,
    ignore: &'static str,
    key: &'static str,
    course: &'static str,
    label: &'static str,
}

fn field_words(site: &Site) -> Result<FieldWords, String> {
    match site.id {
        "zybooks" => Ok(FieldWords {
            target: "zybooks credential target",
            ignore: "zybook ignore",
            key: "zybook code",
            course: "zybook course",
            label: "zybook label",
        }),
        "vhl" => Ok(FieldWords {
            target: "vhl credential target",
            ignore: "vhl ignore",
            key: "vhl section",
            course: "vhl course",
            label: "vhl label",
        }),
        other => Err(format!("{other}: no config block field names in sites.rs — a table bug, not a student's")),
    }
}

/// D1.3's port of `scaffold::yaml_scalar`, byte for byte: always single-quoted (no escape processing
/// inside, a `'` doubled), and a control character refused by field name rather than written out. Not a
/// second emitter: it quotes the scalars of a config block's own lines and nothing else.
fn quoted(field: &str, value: &str) -> Result<String, String> {
    if let Some(c) = value.chars().find(|c| c.is_control()) {
        return Err(format!("{field}: control character U+{:04X} is not allowed", c as u32));
    }
    Ok(format!("'{}'", value.replace('\'', "''")))
}

/// D1.3, the one block writer: the `<id>:` block of `coursework:` at `indent` spaces, nesting by two, in
/// setup's order: `enabled`, `credential_target`, `ignore:` (only for a row with an `ignore_seed`), the
/// row's defaults, then its mapping field. Setup and Add a source both write through it, so a site
/// added later is byte for byte the block it would have had at setup. Refuses ignore codes for a row
/// whose block has no `ignore:` line, rather than dropping them.
pub fn config_block(
    site: &Site,
    indent: usize,
    target: &str,
    ignore: &[&str],
    mappings: &[MapEntry<'_>],
) -> Result<String, String> {
    if site.ignore_seed.is_none() && !ignore.is_empty() {
        return Err(format!("{} ignore codes are set but its block has no ignore list — a plan bug, not a student's", site.id));
    }
    let words = field_words(site)?;
    let pad = " ".repeat(indent);
    let child = " ".repeat(indent + 2);
    let item = " ".repeat(indent + 4);
    let leaf = " ".repeat(indent + 6);
    let mut s = format!("{pad}{}:\n{child}enabled: true\n", site.id);
    s.push_str(&format!("{child}credential_target: {}\n", quoted(words.target, target)?));
    if site.ignore_seed.is_some() {
        if ignore.is_empty() {
            s.push_str(&format!("{child}ignore: []\n"));
        } else {
            s.push_str(&format!("{child}ignore:\n"));
            for code in ignore {
                s.push_str(&format!("{item}- {}\n", quoted(words.ignore, code)?));
            }
        }
    }
    for line in site.config_defaults {
        s.push_str(&format!("{child}{line}\n"));
    }
    if mappings.is_empty() {
        s.push_str(&format!("{child}{}: {{}}\n", site.mapping_field));
    } else {
        s.push_str(&format!("{child}{}:\n", site.mapping_field));
        for entry in mappings {
            s.push_str(&format!(
                "{item}{}:\n{leaf}course: {}\n{leaf}label: {}\n",
                quoted(words.key, entry.key)?,
                quoted(words.course, entry.course)?,
                quoted(words.label, entry.label)?
            ));
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZYBOOKS_OPEN: &str = "  zybooks:\n    enabled: true\n    credential_target: 'knowlu/profile_0123456789/zybooks'\n";
    const ZYBOOKS_DEFAULTS_BYTES: &str = "    categories:\n      HW: hw\n      Lab: lab\n      Project: project\n\
                                          \x20   effort:\n      minutes_per_section: 6\n      floors:\n        hw: 0.25\n        lab: 0.5\n        project: 1.0\n\
                                          \x20   importance:\n      hw: 2\n      lab: 2\n      project: 2\n";
    const VHL_OPEN: &str = "  vhl:\n    enabled: true\n    credential_target: 'knowlu/profile_0123456789/vhl'\n    importance: 3\n";

    fn zybooks() -> &'static Site {
        site("zybooks").expect("the zybooks row")
    }

    fn vhl() -> &'static Site {
        site("vhl").expect("the vhl row")
    }

    const BOOK: MapEntry<'static> = MapEntry { key: "EXBIO200Spring2027", course: "bio-200", label: "BIO 200" };
    const SECTION: MapEntry<'static> = MapEntry { key: "7654321", course: "sp-101", label: "SP 101 Tarea" };

    /// D1.3: the zyBooks block at indent 2 is the coursework lines of T1's pin (`app/tests/scaffold.rs`,
    /// `ingest_yaml_writes_todays_exact_bytes_for_each_coursework_plan`), bare and mapped.
    #[test]
    fn config_block_writes_setups_zybooks_block() {
        let bare = config_block(zybooks(), 2, "knowlu/profile_0123456789/zybooks", &[], &[]).unwrap();
        assert_eq!(bare, [ZYBOOKS_OPEN, "    ignore: []\n", ZYBOOKS_DEFAULTS_BYTES, "    courses: {}\n"].concat());

        let mapped =
            config_block(zybooks(), 2, "knowlu/profile_0123456789/zybooks", &["HowToUseZyBooks2"], &[BOOK]).unwrap();
        assert_eq!(
            mapped,
            [
                ZYBOOKS_OPEN,
                "    ignore:\n      - 'HowToUseZyBooks2'\n",
                ZYBOOKS_DEFAULTS_BYTES,
                "    courses:\n      'EXBIO200Spring2027':\n        course: 'bio-200'\n        label: 'BIO 200'\n",
            ]
            .concat()
        );
    }

    /// D1.3: the VHL block at indent 2, bare and with one section. It has no `ignore:` line.
    #[test]
    fn config_block_writes_setups_vhl_block() {
        let bare = config_block(vhl(), 2, "knowlu/profile_0123456789/vhl", &[], &[]).unwrap();
        assert_eq!(bare, [VHL_OPEN, "    sections: {}\n"].concat());

        let mapped = config_block(vhl(), 2, "knowlu/profile_0123456789/vhl", &[], &[SECTION]).unwrap();
        assert_eq!(
            mapped,
            [VHL_OPEN, "    sections:\n      '7654321':\n        course: 'sp-101'\n        label: 'SP 101 Tarea'\n"].concat()
        );
    }

    /// The block nests by two from any indent, and quotes as the scaffold does: a `'` is doubled.
    #[test]
    fn config_block_nests_by_two_from_its_indent_and_doubles_a_quote() {
        let entry = MapEntry { key: "7654321", course: "sp-101", label: "Tarea d'espa\u{f1}ol" };
        let block = config_block(vhl(), 0, "knowlu/p/vhl", &[], &[entry]).unwrap();
        assert_eq!(
            block,
            "vhl:\n  enabled: true\n  credential_target: 'knowlu/p/vhl'\n  importance: 3\n  sections:\n    \
             '7654321':\n      course: 'sp-101'\n      label: 'Tarea d''espa\u{f1}ol'\n"
        );
    }

    /// T1's refusal pins hold: a control character is refused by the scaffold's field name, whole.
    #[test]
    fn config_block_refuses_a_control_character_by_the_scaffolds_field_name() {
        let target = "knowlu/profile_0123456789/zybooks";
        let book = MapEntry { course: "bio\u{7}200", ..BOOK };
        assert_eq!(
            config_block(zybooks(), 2, target, &[], &[book]).unwrap_err(),
            "zybook course: control character U+0007 is not allowed"
        );
        let section = MapEntry { label: "SP 101\u{1}Tarea", ..SECTION };
        assert_eq!(
            config_block(vhl(), 2, "knowlu/profile_0123456789/vhl", &[], &[section]).unwrap_err(),
            "vhl label: control character U+0001 is not allowed"
        );
        for (row, target, ignore, entry, field) in [
            (zybooks(), "knowlu/p/zy\u{0}books", &[][..], BOOK, "zybooks credential target"),
            (zybooks(), target, &["How\nTo"][..], BOOK, "zybook ignore"),
            (zybooks(), target, &[][..], MapEntry { key: "EX\tBIO", ..BOOK }, "zybook code"),
            (zybooks(), target, &[][..], MapEntry { label: "BIO\r200", ..BOOK }, "zybook label"),
            (vhl(), "knowlu/p/v\u{1b}hl", &[][..], SECTION, "vhl credential target"),
            (vhl(), "knowlu/p/vhl", &[][..], MapEntry { key: "765\n4321", ..SECTION }, "vhl section"),
            (vhl(), "knowlu/p/vhl", &[][..], MapEntry { course: "sp\u{7f}101", ..SECTION }, "vhl course"),
        ] {
            let err = config_block(row, 2, target, ignore, &[entry]).unwrap_err();
            assert!(err.starts_with(&format!("{field}: control character U+")), "{field}: {err}");
        }
    }

    /// A row whose block has no `ignore:` line refuses ignore codes rather than dropping them.
    #[test]
    fn config_block_refuses_ignore_codes_for_a_row_with_no_ignore_line() {
        let err = config_block(vhl(), 2, "knowlu/p/vhl", &["HowToUseZyBooks2"], &[]).unwrap_err();
        assert!(err.contains("ignore"), "{err}");
    }

    /// D9.2: the two comment lines, without naming Windows.
    #[test]
    fn the_config_comment_is_d9_2s_two_lines() {
        assert_eq!(
            CONFIG_COMMENT,
            "# Passwords are NOT here. They live in your operating system's credential store under\n\
             # the credential_target names below.\n"
        );
    }

    /// D2.1: a trailing dot is stripped once (the relay's rule 3), and a host that ends in a number is an
    /// IP literal however it is spelled.
    #[test]
    fn url_allowed_strips_one_trailing_dot_and_refuses_a_numeric_host() {
        assert!(url_allowed(vhl(), "https://www.vhlcentral.com./"));
        assert!(!url_allowed(vhl(), "https://www.vhlcentral.com../"));
        assert!(!url_allowed(vhl(), "https://www.vhlcentral.com:0443/"));
        assert!(!url_allowed(vhl(), "https://www.vhlcentral.com:/"));
        let row = Site { hosts: &["*.zybooks.com", "127.1", "0x7f.1"], ..*zybooks() };
        for url in ["https://127.1/", "https://0x7f.1/", "https://1.zybooks.com.1/"] {
            assert!(!url_allowed(&row, url), "{url}");
        }
    }
}
