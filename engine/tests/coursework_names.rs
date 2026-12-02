//! v0.4.4 T1 (plan `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md`, spec D1.1): pins of
//! the names a coursework run gives the two sites today, before the site table moves where those
//! names come from. The table changes where a name comes from, never the name.
//!
//! The readers are injected (`main_with_sources`' own seam) and no vault here has a
//! `config/cloud.yaml`, so nothing reads a credential store or the network and every test holds on
//! every system. Every code, course and section is invented; every vault lives under the temp
//! directory.

use std::path::{Path, PathBuf};

use jiff::civil::date;
use jiff::tz::TimeZone;
use knowlu_engine::coursework::{main_with_sources, redact, Assignment, Fetcher, SourceError};
use serde_yaml_ng::{Mapping, Value as Yaml};

fn vault(tag: &str, ingest_yaml: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("knowlu-coursework-names-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for folder in ["config", "state", "tasks"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
    }
    std::fs::write(dir.join("config").join("ingest.yaml"), ingest_yaml).unwrap();
    dir
}

/// One item from a reader, due far enough ahead that it is created live and never archived.
fn item(uid: &str, slug: &str, created_by: &str) -> Assignment {
    Assignment {
        uid: uid.to_string(),
        slug: slug.to_string(),
        title: slug.to_string(),
        due: date(2099, 1, 15).at(23, 59, 0, 0),
        course: Some("bio-200".to_string()),
        effort_hours: 1.0,
        effort_confidence: "low".to_string(),
        effort_source: "inferred".to_string(),
        importance: 2,
        importance_reason: "reason text".to_string(),
        progress: 0,
        created_by: created_by.to_string(),
        body: "body text".to_string(),
    }
}

/// The step records of the one coursework run in `vault`, in order: (name, the keys of its counts,
/// its counts).
fn coursework_steps(vault: &Path) -> Vec<(String, Vec<String>, serde_json::Value)> {
    let day = knowlu_engine::runs::Runs::new(vault).read(None);
    let rid = day
        .iter()
        .find(|r| r.get("runner").and_then(|v| v.as_str()) == Some("coursework"))
        .and_then(|r| r.get("run_id").and_then(|v| v.as_str()))
        .expect("a coursework run was started")
        .to_string();
    day.iter()
        .filter(|r| r.get("run_id").and_then(|v| v.as_str()) == Some(rid.as_str()))
        .filter(|r| r.get("phase").and_then(|v| v.as_str()) == Some("step"))
        .map(|r| {
            let counts = r["counts"].clone();
            let keys = counts.as_object().unwrap().keys().cloned().collect();
            (r["name"].as_str().unwrap().to_string(), keys, counts)
        })
        .collect()
}

/// Spec D1.1, "run-record step name": a run records `zybooks`, `vhl`, then `sync`, whether the vault
/// has both blocks or no `coursework:` block at all. Run records are a contract with existing vaults,
/// so the count keys are pinned with the names.
#[test]
fn a_run_records_zybooks_then_vhl_then_sync_with_or_without_coursework() {
    let zy = |_: &Mapping, _: &TimeZone, _: &mut Vec<String>| -> Result<Vec<Assignment>, SourceError> {
        Ok(vec![item("zybooks:9900001", "bio-200-hw-01", "zybooks")])
    };
    let vhl = |_: &Mapping, _: &TimeZone, _: &mut Vec<String>| -> Result<Vec<Assignment>, SourceError> {
        Ok(vec![item("vhl:7654321:2099-01-15", "sp-101-tarea-01", "vhl")])
    };
    let fetchers: [(&str, Fetcher); 2] = [("zybooks", &zy), ("vhl", &vhl)];
    let sync_keys = vec!["archived", "created", "skipped", "updated"];

    let both = vault(
        "both",
        "timezone: America/Chicago\ncoursework:\n  zybooks:\n    enabled: true\n  vhl:\n    enabled: true\n",
    );
    assert_eq!(main_with_sources(&both, false, "local-runner", None, Some(&fetchers), None), 0);
    let steps = coursework_steps(&both);
    let names: Vec<&str> = steps.iter().map(|(n, _, _)| n.as_str()).collect();
    assert_eq!(names, ["zybooks", "vhl", "sync"]);
    assert_eq!(steps[0].1, ["items"]);
    assert_eq!(steps[0].2["items"], 1, "a zybooks step counts the items whose uid starts `zybooks:`");
    assert_eq!(steps[1].1, ["items"]);
    assert_eq!(steps[1].2["items"], 1, "a vhl step counts the items whose uid starts `vhl:`");
    let mut keys = steps[2].1.clone();
    keys.sort();
    assert_eq!(keys, sync_keys);
    let _ = std::fs::remove_dir_all(&both);

    let none = vault("none", "timezone: America/Chicago\n");
    assert_eq!(main_with_sources(&none, false, "local-runner", None, Some(&fetchers), None), 0);
    let steps = coursework_steps(&none);
    let names: Vec<&str> = steps.iter().map(|(n, _, _)| n.as_str()).collect();
    assert_eq!(names, ["zybooks", "vhl", "sync"], "both sites are stepped even with no coursework block");
    assert_eq!(steps[0].2["items"], 0);
    assert_eq!(steps[1].2["items"], 0);
    let mut keys = steps[2].1.clone();
    keys.sort();
    assert_eq!(keys, sync_keys);
    let _ = std::fs::remove_dir_all(&none);
}

/// Spec D1.1 and D1.2, "redaction": what of one sample config may travel to `/ingest-coursework`,
/// per site. The sample carries every key either site allows plus the device's own settings, which
/// neither may send. Each site's keys come out in its allowlist's order.
#[test]
fn redact_keeps_only_each_sites_allowlist_in_its_order() {
    let cfg = knowlu_engine::yaml::mapping_of(concat!(
        "enabled: true\n",
        "credential_target: knowlu/test-profile/site\n",
        "base_url: https://vhl.example.invalid\n",
        "importance_reason: set by hand\n",
        "sections:\n  '7654321':\n    course: sp-101\n    label: SP 101 Tarea\n",
        "importance:\n  hw: 2\n",
        "effort:\n  minutes_per_section: 6\n",
        "categories:\n  HW: hw\n",
        "ignore:\n  - HowToUseZyBooks2\n",
        "courses:\n  EXBIO200Spring2027:\n    course: bio-200\n    label: BIO 200\n",
    ));
    let keys = |m: &Mapping| -> Vec<String> {
        m.keys().map(|k| k.as_str().unwrap_or_default().to_string()).collect()
    };

    let zybooks = redact(&cfg, "zybooks");
    assert_eq!(keys(&zybooks), ["courses", "ignore", "categories", "effort", "importance"]);
    assert_eq!(
        Yaml::Mapping(zybooks),
        Yaml::Mapping(knowlu_engine::yaml::mapping_of(concat!(
            "courses:\n  EXBIO200Spring2027:\n    course: bio-200\n    label: BIO 200\n",
            "ignore:\n  - HowToUseZyBooks2\n",
            "categories:\n  HW: hw\n",
            "effort:\n  minutes_per_section: 6\n",
            "importance:\n  hw: 2\n",
        )))
    );

    let vhl = redact(&cfg, "vhl");
    assert_eq!(keys(&vhl), ["sections", "importance", "importance_reason"]);
    assert_eq!(
        Yaml::Mapping(vhl),
        Yaml::Mapping(knowlu_engine::yaml::mapping_of(concat!(
            "sections:\n  '7654321':\n    course: sp-101\n    label: SP 101 Tarea\n",
            "importance:\n  hw: 2\n",
            "importance_reason: set by hand\n",
        )))
    );
}
