//! Static pins on the GitHub workflows: an action referenced by a floating tag can change under
//! us, `pull_request_target` hands secrets to fork code, and a secret renamed in the workflow but not
//! in the repository settings fails only on release day.
use std::path::Path;

fn workflow(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".github").join("workflows").join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Every workflow file, so a workflow added later is pinned by the same tests without anyone
/// remembering to list it here.
fn all_workflows() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".github").join("workflows");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".yml") || n.ends_with(".yaml"))
        .collect();
    names.sort();
    assert!(names.len() >= 3, "expected ci.yml, release.yml and security.yml, found {names:?}");
    names
}

fn uses_lines(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| l.starts_with("- uses:") || l.starts_with("uses:")).map(String::from).collect()
}

/// R2-7: the block for one top-level job, `<name>:` through the line directly before the NEXT
/// top-level job key (`^  [a-z-]+:$`, two-space indent) or EOF — never simply "to end of file",
/// which was correct only by accident while the named job happened to be the workflow's last one.
/// A job appended after it would otherwise let that later job's own content satisfy assertions
/// meant for this one.
fn job_block<'a>(text: &'a str, name: &str) -> &'a str {
    let key_re = regex::Regex::new(r"(?m)^  [a-z-]+:\s*$").unwrap();
    let starts: Vec<usize> = key_re.find_iter(text).map(|m| m.start()).collect();
    let needle = format!("  {name}:");
    let job_start = *starts
        .iter()
        .find(|&&s| text[s..].starts_with(&needle))
        .unwrap_or_else(|| panic!("{name}: no such top-level job key"));
    let job_end = starts.into_iter().find(|&s| s > job_start).unwrap_or(text.len());
    &text[job_start..job_end]
}

#[test]
fn every_action_is_pinned_to_a_full_commit_sha() {
    for name in all_workflows() {
        let name = name.as_str();
        for line in uses_lines(&workflow(name)) {
            let re = regex::Regex::new(r"uses:\s*\S+@[0-9a-f]{40}(\s+#.*)?$").unwrap();
            assert!(re.is_match(&line), "{name}: not SHA-pinned: {line}");
        }
    }
}

#[test]
fn no_workflow_uses_pull_request_target() {
    for name in all_workflows() {
        let name = name.as_str();
        assert!(!workflow(name).contains("pull_request_target"), "{name} uses pull_request_target");
    }
}

#[test]
fn release_runs_only_on_version_tags_and_names_every_secret_the_script_needs() {
    let r = workflow("release.yml");
    assert!(r.contains("tags:") && r.contains("'v*'"), "release.yml must trigger on tags v*");
    for s in [
        "TAURI_SIGNING_PRIVATE_KEY", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD",
        "AZURE_CLIENT_ID", "AZURE_TENANT_ID", "AZURE_SUBSCRIPTION_ID",
        "CLOUDFLARE_API_TOKEN", "CLOUDFLARE_ACCOUNT_ID",
    ] {
        assert!(r.contains(&format!("secrets.{s}")), "release.yml does not reference secrets.{s}");
    }
    assert!(r.contains("id-token: write"), "release.yml needs id-token: write for Azure OIDC");
}

/// The unsigned-release switch (C0, 2026-09-17: Quinn cannot complete Trusted Signing's identity
/// verification for now). Authenticode is skipped ONLY when the repository VARIABLE
/// `RELEASE_AUTHENTICODE` is the literal `off` — never because a secret or a variable happens to be
/// missing, which is how an unsigned installer would otherwise ship by accident — and the release
/// then says so in its notes and asserts it in its check. The updater signature is never optional.
#[test]
fn release_ships_unsigned_only_on_the_explicit_variable() {
    let r = workflow("release.yml");
    let gate = "if: vars.RELEASE_AUTHENTICODE != 'off'";
    assert_eq!(r.matches(gate).count(), 3, "azure/login, the signing client and the profile step must each carry `{gate}`");
    let branch = "$env:RELEASE_AUTHENTICODE -eq \"off\"";
    assert!(r.matches(branch).count() >= 3, "the notes, the release.ps1 call and the verify step must each branch on `{branch}`");
    assert!(r.contains("NotSigned"), "the verify step must assert NotSigned on the unsigned path, not skip the check");
    assert!(r.contains("**Unsigned build.**"), "the release notes must say the build is unsigned");
    for line in r.lines().map(str::trim).filter(|l| l.starts_with("if:")) {
        assert!(!line.contains("secrets."), "never key a step on a secret's presence: {line}");
    }
}

/// C0 (2026-09-17): the first release run spent 21 of its 40 minutes compiling tauri-cli from
/// source (run 35179886527). The CLI is a tool, not the product: it is downloaded prebuilt for the
/// exact pinned version and checked against a SHA-256 spelled in the workflow - the contract
/// every downloaded tool follows - so a bump is the version AND the hash, and a wrong
/// archive stops the run before anything is built.
#[test]
fn release_downloads_tauri_cli_prebuilt_and_pinned_by_sha256_never_compiles_it() {
    let r = workflow("release.yml");
    assert!(!r.contains("cargo install tauri-cli"), "release.yml must not compile tauri-cli from source");
    assert!(r.contains(r"scripts\ci\tauri-cli.ps1"), "the tauri-cli step must run scripts\\ci\\tauri-cli.ps1");
    let version = regex::Regex::new(r#"TAURI_CLI_VERSION:\s*"(\d+\.\d+\.\d+)""#).unwrap()
        .captures(&r).map(|c| c[1].to_string()).expect("release.yml must pin TAURI_CLI_VERSION");
    let sha = regex::Regex::new(r#"TAURI_CLI_SHA256:\s*"([0-9a-f]{64})""#).unwrap()
        .captures(&r).map(|c| c[1].to_string()).expect("release.yml must pin TAURI_CLI_SHA256 as 64 lowercase hex characters");
    assert_eq!(sha.len(), 64);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let script = std::fs::read_to_string(root.join("scripts").join("ci").join("tauri-cli.ps1")).expect("scripts/ci/tauri-cli.ps1");
    assert!(script.contains("Get-FileHash") && script.contains("SHA256"), "the script must verify the archive with Get-FileHash SHA256");
    assert!(script.contains("mismatch"), "the script must throw on a hash mismatch");
    assert!(script.contains("cargo-tauri-x86_64-pc-windows-msvc.zip"), "the script must download Tauri's own prebuilt Windows archive");
    // release.ps1 names the tauri-cli version it was written against; the two pins never drift apart.
    let release_ps1 = std::fs::read_to_string(root.join("scripts").join("release.ps1")).expect("scripts/release.ps1");
    assert!(release_ps1.contains(&format!("tauri-cli {version}")), "scripts/release.ps1 must name tauri-cli {version}, the version release.yml pins");
}

/// L10 (release run 39643305066, 2026-10-21): without `--target`, tauri-cli names the externalBin it
/// looks for by the triple the CLI ITSELF was compiled for (tauri-cli 2.11.4, get_bundler_settings ->
/// tauri_utils::platform::target_triple()), and the prebuilt CLI is MSVC while release.ps1 stages the
/// sidecar under rustc's gnu host triple - so the bundle failed on a missing
/// `knowlu-engine-x86_64-pc-windows-msvc.exe`. `tauri build` therefore gets `--target $triple`, the
/// SAME variable that names the staged sidecar, and every lookup of the bundle or the built
/// knowlu.exe follows cargo's per-target output dir, `target\<triple>\release`.
#[test]
fn release_builds_for_the_staged_sidecars_triple_and_reads_its_output_under_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let ps1 = std::fs::read_to_string(root.join("scripts").join("release.ps1")).expect("scripts/release.ps1");
    let yml = workflow("release.yml");
    assert!(
        ps1.contains(r#"$staged = Join-Path $bin ($sidecar + "-" + $triple + ".exe")"#),
        "release.ps1 must stage the sidecar under $triple"
    );
    let args = regex::Regex::new(r"\$buildArgs\s*=\s*@\(([^)]*)\)").unwrap()
        .captures(&ps1).map(|c| c[1].to_string()).expect("release.ps1 must build `$buildArgs = @(...)`");
    let args: Vec<&str> = args.split(',').map(str::trim).collect();
    assert_eq!(args, [r#""tauri""#, r#""build""#, r#""--target""#, "$triple"], "tauri build must be told --target $triple");
    assert!(
        ps1.contains(r#"Join-Path $repo ("target\" + $triple + "\release\bundle\nsis")"#),
        "release.ps1 must read the installer from target\\<triple>\\release\\bundle\\nsis"
    );
    assert!(yml.contains(r#""target\$triple\release\knowlu.exe""#), "release.yml must verify target\\<triple>\\release\\knowlu.exe");
    for (name, text) in [("release.ps1", &ps1), ("release.yml", &yml)] {
        for bare in [r"target\release\bundle", r"target\release\knowlu.exe", "target/release/bundle", "target/release/knowlu.exe"] {
            assert!(!text.contains(bare), "{name} still names {bare}: with --target the bundle and knowlu.exe live under target\\<triple>\\release");
        }
    }
    // Run 39651026811: `rustc -vV | ... | Select-Object -First 1` stops the pipeline before pwsh
    // records rustc's exit, so a fresh step's $LASTEXITCODE stays $null beside a good triple and
    // `$null -ne 0` throws. Capture, then filter.
    for (name, text) in [("release.ps1", &ps1), ("release.yml", &yml)] {
        for line in text.lines().filter(|l| l.contains("rustc -vV |")) {
            assert!(!line.contains("Select-Object -First"), "{name} cuts rustc's own pipeline short: {}", line.trim());
        }
    }
}

/// C0 (2026-09-17): build and publish are two jobs joined by an artifact, so a publish-only failure
/// - the first release run's, a wrong Cloudflare token after a 40-minute build - reruns in minutes
/// with `gh run rerun --failed`; the build restores no cache (2026-11-09, Quinn: a cache written by
/// a main CI run must never reach the signing job, zizmor `cache-poisoning`); and each job
/// holds only the permission it uses (OIDC in build, the Release in publish). The publish job never
/// compiles, signs or reads a signing secret.
#[test]
fn release_builds_and_publishes_in_two_jobs_joined_by_an_artifact() {
    let r = workflow("release.yml");
    let build = job_block(&r, "build");
    let publish = job_block(&r, "publish");
    assert!(publish.contains("needs: build"), "publish must depend on build");
    assert!(build.contains("actions/upload-artifact@") && !publish.contains("actions/upload-artifact@"), "build uploads the artifact");
    assert!(publish.contains("actions/download-artifact@") && !build.contains("actions/download-artifact@"), "publish downloads the artifact");
    assert!(!build.contains("rust-cache") && !build.contains("actions/cache"), "the signing job must build from scratch, never from a cache CI wrote");
    assert!(build.contains("id-token: write") && !publish.contains("id-token: write"), "only build needs the OIDC token");
    assert!(publish.contains("contents: write") && !build.contains("contents: write"), "only publish needs to write the Release");
    let before_jobs = r.split("\njobs:").next().unwrap();
    assert!(!before_jobs.lines().any(|l| l.trim() == "permissions:"), "no workflow-level permissions block: each job declares its own");
    for s in ["release.ps1", "cargo", "azure/login", "verify Authenticode", "TAURI_SIGNING_PRIVATE_KEY"] {
        assert!(build.contains(s), "build must carry {s}");
        assert!(!publish.contains(s), "publish must not mention {s} - it never compiles or signs");
    }
    for s in ["cloudflare/wrangler-action@", "gh release create"] {
        assert!(publish.contains(s), "publish must carry {s}");
        assert!(!build.contains(s), "build must not publish: {s}");
    }
    assert_eq!(r.matches("environment: release").count(), 2, "both jobs declare the release environment: build for the OIDC subject, publish for the reviewer gate");
    assert!(publish.contains("needs.build.outputs.installer"), "publish names the installer through the build job's outputs");
}

#[test]
fn ci_enforces_zero_warnings_and_the_eol_contract() {
    let c = workflow("ci.yml");
    assert!(c.contains("RUSTFLAGS") && c.contains("-D warnings"), "ci.yml must set RUSTFLAGS=-D warnings");
    assert!(c.contains("scripts/ci/eol-check.ps1"), "ci.yml must run the eol check");
    assert!(c.contains("cargo test --workspace"), "ci.yml must test the whole workspace");
}

/// 2026-09-22 (Quinn: the Actions minutes ran out; this laptop becomes a runner). Every `ci.yml` job
/// takes its runner from ONE switch — the repository variable `CI_SELF_HOSTED` — and falls back to
/// the hosted image it used before, so going back is deleting a variable, never a code change. The
/// release workflow never runs self-hosted: its signing and publish secrets stay on GitHub's machines.
#[test]
fn ci_jobs_run_self_hosted_only_behind_the_switch_and_release_never_does() {
    let c = workflow("ci.yml");
    let switch = "vars.CI_SELF_HOSTED == 'on' && fromJSON('[\"self-hosted\",\"windows\",\"x64\",\"knowlu-ci\"]')";
    for (job, fallback) in [("test", "windows-latest"), ("cloud", "ubuntu-latest"), ("eval-gate", "ubuntu-latest")] {
        let block = job_block(&c, job);
        let expected = format!("runs-on: ${{{{ {switch} || '{fallback}' }}}}");
        assert!(block.contains(&expected), "{job}: expected `{expected}` in:\n{block}");
        assert_eq!(block.matches("runs-on:").count(), 1, "{job}: exactly one runs-on");
    }
    assert!(!workflow("release.yml").contains("self-hosted"), "release.yml must never run self-hosted");
    assert!(!workflow("release.yml").contains("CI_SELF_HOSTED"), "release.yml must not read the CI switch");
}

/// A-6 (C2 final review): the eval gate exists, never runs on a plain push (a fork PR's `push` to
/// its own branch must not spend the staging service-role key), and names both secrets it needs —
/// so a secret renamed here but not in the repository's settings fails this test rather than only
/// on the first PR that touches a prompt.
#[test]
fn the_eval_gate_job_exists_is_pull_request_only_and_names_both_its_secrets() {
    let c = workflow("ci.yml");
    let job = job_block(&c, "eval-gate");
    assert!(
        job.contains("if: ${{ !cancelled() && github.event_name == 'pull_request' }}"),
        "eval-gate must run only on pull_request: {job}"
    );
    assert!(job.contains("secrets.OPENROUTER_API_KEY"), "eval-gate must reference secrets.OPENROUTER_API_KEY");
    assert!(
        job.contains("secrets.SUPABASE_STAGING_SERVICE_ROLE_KEY"),
        "eval-gate must reference secrets.SUPABASE_STAGING_SERVICE_ROLE_KEY"
    );
    // Provider swap Task 4: the eval runner now calls OpenRouter, so the Anthropic secret has no
    // reason to be in this job at all — its lingering presence would mean a key nothing reads.
    assert!(
        !job.contains("secrets.ANTHROPIC_API_KEY"),
        "eval-gate must not reference secrets.ANTHROPIC_API_KEY any more: {job}"
    );
}

/// R2-7's own regression test: with `job_block` unbounded (the pre-fix "to end of file" slice), a
/// job appended after `eval-gate:` whose OWN body happens to contain everything the assertions look
/// for would let a real `eval-gate` job that is missing all three pass anyway. This proves the block
/// stops at the next top-level job key, so `eval-gate`'s own (empty) body is what gets asserted on.
#[test]
fn job_block_stops_at_the_next_top_level_job_never_reads_into_it() {
    let synthetic = "\
name: ci
jobs:
  eval-gate:
    runs-on: ubuntu-latest
  zzz-later-job:
    if: github.event_name == 'pull_request'
    steps:
      - run: echo \"uses secrets.OPENROUTER_API_KEY and secrets.SUPABASE_STAGING_SERVICE_ROLE_KEY\"
";
    let job = job_block(synthetic, "eval-gate");
    assert!(!job.contains("zzz-later-job"), "the block must not reach the next job at all: {job:?}");
    assert!(!job.contains("if: github.event_name == 'pull_request'"), "the later job's content leaked in: {job:?}");
    assert!(!job.contains("secrets.OPENROUTER_API_KEY"), "the later job's content leaked in: {job:?}");

    // And with no job after it, the block still reaches EOF exactly as before.
    let last = "\
name: ci
jobs:
  earlier-job:
    runs-on: ubuntu-latest
  eval-gate:
    if: github.event_name == 'pull_request'
";
    let job = job_block(last, "eval-gate");
    assert!(job.contains("if: github.event_name == 'pull_request'"), "eval-gate as the last job must still be read to EOF: {job:?}");
}

/// The docs-only deadlock: `paths-ignore` on the triggers meant a document-only PR never reported the
/// three REQUIRED checks (branch protection names `test`, `cloud`, `eval-gate`), so it could never
/// merge. The triggers now carry no path filter; a first `changes` job decides, with plain git, whether
/// anything outside the document paths changed, and the heavy steps of the three required jobs skip
/// on `needs.changes.outputs.code` while the jobs themselves always run and succeed. A job-level `if`
/// that names `changes` (or any `if` on `test`/`cloud`) would skip the check again and reopen the
/// deadlock; `eval-gate`'s one job-level `if` is its pull-request-only trigger and nothing else.
///
/// The gate must also never fail open (a skipped job reads as a pass to a required check). Two holes
/// are closed here: `git diff --name-only` pairs a rename into one destination path, so a source file
/// moved into `docs/` would read as a document-only change (`--no-renames` lists the deleted source
/// too); and a failed `changes` job would skip every job that `needs` it. So each of the three jobs
/// carries exactly one job-level `if`, `!cancelled()` (plus `eval-gate`'s pull-request trigger), which
/// runs it even when `changes` failed, and every step condition reads `code != 'false'` or
/// `code == 'false'`, never `== 'true'`, so a missing output runs everything.
#[test]
fn docs_only_changes_still_report_the_three_required_checks() {
    let c = workflow("ci.yml");
    assert!(!c.contains("paths-ignore"), "ci.yml must not use paths-ignore: a docs-only PR would never report the required checks");
    let changes = job_block(&c, "changes");
    assert!(changes.contains("git diff --no-renames --name-only"), "`changes` must decide with plain git and without rename detection: {changes}");
    assert!(changes.contains("outputs:") && changes.contains("code:"), "`changes` must publish a `code` output: {changes}");
    assert!(changes.contains("0000000000000000000000000000000000000000"), "`changes` must treat the zero before-sha as code changed");
    for job in ["test", "cloud", "eval-gate"] {
        let block = job_block(&c, job);
        assert!(block.contains("changes"), "{job}: must depend on the `changes` job");
        let job_ifs: Vec<&str> = block.lines().filter(|l| l.starts_with("    if:")).collect();
        match job {
            "eval-gate" => assert_eq!(
                job_ifs,
                ["    if: ${{ !cancelled() && github.event_name == 'pull_request' }}"],
                "eval-gate's only job-level if is its trigger, behind !cancelled()"
            ),
            _ => assert_eq!(job_ifs, ["    if: ${{ !cancelled() }}"], "{job}: the only job-level if is !cancelled(), so a failed `changes` cannot skip it"),
        }
        assert!(!block.contains("outputs.code == 'true'"), "{job}: a step keyed on `== 'true'` fails open when `changes` fails: {block}");
        assert!(!block.contains("code != 'true'"), "{job}: `!= 'true'` runs the no-op when the output is missing: {block}");
        assert!(block.contains("needs.changes.outputs.code"), "{job}: heavy steps must key on needs.changes.outputs.code");
    }
}

/// D18, as Quinn ruled it on 2026-10-04 (session 4): email forwarding may merge to `main` before
/// privacy bump #1, but no release may ship it until the page discloses it. The guard is
/// mechanical: `scripts/ci/privacy-guard.ps1` is the build job's first step after checkout, runs
/// unconditionally, and fails the release while any mail marker is in the tree and
/// `account::PRIVACY_VERSION` is on or before `2026-09-24`, the version the lane was signed against.
#[test]
fn release_refuses_mail_code_until_privacy_bump_1() {
    let r = workflow("release.yml");
    let build = job_block(&r, "build");
    let call = r".\scripts\ci\privacy-guard.ps1";
    assert_eq!(r.matches(call).count(), 1, "release.yml must run {call} exactly once");
    let at = build.find(call).expect("the guard must run in the build job, before anything is built");
    for later in [r".\scripts\ci\toolchain.ps1", "name: tauri-cli", r".\scripts\release.ps1", "actions/upload-artifact@"] {
        let l = build.find(later).unwrap_or_else(|| panic!("build job lost {later}"));
        assert!(at < l, "the guard must run before {later}");
    }
    // The step itself: from its `- name:` to the next step. No `if:` may skip it.
    let start = build[..at].rfind("      - ").expect("the guard is a step");
    let end = build[at..].find("\n      - ").map_or(build.len(), |e| at + e);
    let step = &build[start..end];
    assert!(step.contains("name: privacy guard (D18)"), "the step is named for D18: {step}");
    assert!(!step.contains("if:") && !step.contains("continue-on-error"), "the guard is never skipped or softened: {step}");
}

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Runs the guard against `tree`; `(passed, output)`.
fn privacy_guard(tree: &Path) -> (bool, String) {
    let script = root().join("scripts").join("ci").join("privacy-guard.ps1");
    assert!(script.is_file(), "{} is missing", script.display());
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-Root")
        .arg(tree)
        .output()
        .expect("powershell");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.success(), text)
}

/// A synthetic tree under the system temp directory: `account.rs` (when `version` is `Some`) and
/// the named marker paths. Removed on drop.
struct Tree(std::path::PathBuf);
impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn tree(tag: &str, version: Option<&str>, markers: &[&str]) -> Tree {
    let dir = std::env::temp_dir().join(format!("knowlu-privacy-guard-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("app").join("src")).unwrap();
    if let Some(v) = version {
        let account = format!("pub const TOS_VERSION: &str = \"2026-09-16\";\npub const PRIVACY_VERSION: &str = \"{v}\";\n");
        std::fs::write(dir.join("app").join("src").join("account.rs"), account).unwrap();
    }
    for m in markers {
        let p = dir.join(m);
        if m.ends_with(".rs") {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "// marker\n").unwrap();
        } else {
            std::fs::create_dir_all(&p).unwrap();
        }
    }
    Tree(dir)
}

const MAIL_MARKERS: [&str; 3] = ["cloud/supabase/functions/mail-inbound", "app/src/mail_steps.rs", "engine/src/mailreconcile"];

/// The guard's condition, run for real against synthetic trees: each mail marker alone blocks a
/// release at or before `2026-09-24`; a later version or a tree without mail code passes; an
/// unreadable version blocks (fail closed); and on this very tree the verdict is the one the rule
/// gives, so a moved marker or `account.rs` cannot quietly turn the guard into a pass.
#[test]
fn the_privacy_guard_blocks_mail_code_at_or_before_the_pre_bump_version() {
    for (i, m) in MAIL_MARKERS.iter().enumerate() {
        for v in ["2026-09-24", "2026-09-16"] {
            let t = tree(&format!("m{i}-{v}"), Some(v), &[m]);
            let (ok, out) = privacy_guard(&t.0);
            assert!(!ok, "{m} with PRIVACY_VERSION {v} must block the release:\n{out}");
            assert!(out.contains("D18") && out.contains(v), "the refusal names D18 and the version:\n{out}");
        }
    }
    let t = tree("bumped", Some("2026-10-15"), &MAIL_MARKERS);
    let (ok, out) = privacy_guard(&t.0);
    assert!(ok, "a version past 2026-09-24 lets mail code ship:\n{out}");
    let t = tree("no-mail", Some("2026-09-24"), &[]);
    let (ok, out) = privacy_guard(&t.0);
    assert!(ok, "a tree without mail code is not D18's business:\n{out}");
    let t = tree("no-account", None, &[MAIL_MARKERS[0]]);
    let (ok, out) = privacy_guard(&t.0);
    assert!(!ok, "no readable PRIVACY_VERSION must block, never pass:\n{out}");
    let t = tree("bad-version", Some("soon"), &[MAIL_MARKERS[0]]);
    let (ok, out) = privacy_guard(&t.0);
    assert!(!ok, "a PRIVACY_VERSION that is not YYYY-MM-DD must block:\n{out}");

    // This tree.
    let account = std::fs::read_to_string(root().join("app").join("src").join("account.rs")).unwrap();
    let version = account.split("pub const PRIVACY_VERSION: &str = \"").nth(1).and_then(|s| s.split('"').next()).unwrap();
    let mail = MAIL_MARKERS.iter().any(|m| root().join(m).exists());
    let (ok, out) = privacy_guard(&root());
    assert_eq!(ok, !(mail && version <= "2026-09-24"), "this tree (mail {mail}, PRIVACY_VERSION {version}):\n{out}");
}

/// The default `-Root "."` is PowerShell's location, not the process's working directory: run by
/// hand after `Set-Location` into the repo from a session started elsewhere, the guard still reads
/// `account.rs` (the .NET file API resolves a relative path against the process directory).
#[test]
fn the_privacy_guard_reads_a_relative_root_from_the_powershell_location() {
    let t = tree("relative", Some("2026-10-15"), &MAIL_MARKERS);
    let script = root().join("scripts").join("ci").join("privacy-guard.ps1");
    let command = format!("Set-Location -LiteralPath '{}'; & '{}'; exit $LASTEXITCODE", t.0.display(), script.display());
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &command])
        .current_dir(std::env::temp_dir())
        .output()
        .expect("powershell");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("is past 2026-09-24"), "a relative root after Set-Location must read the tree's account.rs:\n{text}");
}

/// RLS pgTAP plan, D2 (T3): `cloud-rls` runs the pgTAP suite on a local Supabase database that the
/// CLI builds from the migrations. It takes the required jobs' docs-only shape from day one, so
/// making it required later can never deadlock a document-only PR. It runs on hosted Linux because
/// it needs Linux containers, never behind the Windows self-hosted switch. It holds no secret and
/// names no project, so a fork PR runs it with nothing to withhold. The CLI is checked before it
/// runs, every CLI call reads `cloud/` (where `config.toml` resolves), and every `scripts/ci/` call
/// goes through `bash`, because a script committed from Windows is not executable (r1 I5, M2, M6).
#[test]
fn the_rls_job_is_shaped_to_be_required_runs_hosted_linux_and_holds_no_secret() {
    let c = workflow("ci.yml");
    let job = job_block(&c, "cloud-rls");
    assert!(job.lines().any(|l| l == "    needs: changes"), "cloud-rls must need `changes`:\n{job}");
    let job_ifs: Vec<&str> = job.lines().filter(|l| l.starts_with("    if:")).collect();
    assert_eq!(job_ifs, ["    if: ${{ !cancelled() }}"], "cloud-rls: the only job-level if is !cancelled()");
    let steps: Vec<&str> = job.split("\n      - ").skip(1).collect();
    let ifs = |s: &str| -> Vec<String> {
        s.lines().map(str::trim).filter_map(|l| l.strip_prefix("if:")).map(|v| v.trim().to_string()).collect()
    };
    assert!(steps.len() >= 2, "cloud-rls has a no-op step and the heavy steps:\n{job}");
    assert_eq!(ifs(steps[0]), ["needs.changes.outputs.code == 'false'"], "the first step is the no-op: {}", steps[0]);
    assert!(steps[0].contains("run: echo"), "the no-op step only echoes: {}", steps[0]);
    for s in &steps[1..] {
        let i = ifs(s);
        assert_eq!(i.len(), 1, "every later step carries exactly one if: {s}");
        assert!(i[0].contains("needs.changes.outputs.code != 'false'"), "every later step keys on code != 'false': {s}");
    }
    for bad in ["== 'true'", "!= 'true'"] {
        assert!(!job.contains(bad), "cloud-rls: `{bad}` fails open or runs the no-op when `changes` fails:\n{job}");
    }
    assert_eq!(job.matches("runs-on:").count(), 1, "cloud-rls: exactly one runs-on");
    assert!(job.lines().any(|l| l == "    runs-on: ubuntu-24.04"), "cloud-rls runs on ubuntu-24.04, never ubuntu-latest");
    assert!(!job.contains("CI_SELF_HOSTED"), "cloud-rls needs Linux containers; the self-hosted runner is Windows");
    for f in ["secrets.", "SUPABASE_ACCESS_TOKEN", "supabase link", "db push", "--project-ref", "--linked", "functions deploy"] {
        assert!(!job.contains(f), "cloud-rls is a local database and holds no secret, yet names `{f}`");
    }
    for l in job.lines().filter(|l| l.contains("SMTP_PASSWORD")) {
        assert_eq!(l.trim(), "SMTP_PASSWORD: ci-local-unused", "SMTP_PASSWORD may only be D2's literal fallback");
    }
    assert!(regex::Regex::new(r"SUPABASE_CLI_VERSION: \d+\.\d+\.\d+\n").unwrap().is_match(job), "pin SUPABASE_CLI_VERSION");
    assert!(regex::Regex::new(r"SUPABASE_CLI_SHA256: [0-9a-f]{64}\n").unwrap().is_match(job), "pin SUPABASE_CLI_SHA256");
    // T11 review M7: the job widens nothing. The workflow's `contents: read` is all it needs, so
    // no job-level `permissions:`; it uses no token; and its one `env:` block, the job's, holds
    // exactly the two CLI pins.
    assert!(
        !job.lines().any(|l| l.trim_start().starts_with("permissions:")),
        "cloud-rls sets no permissions of its own; the workflow's contents: read is all it needs:\n{job}"
    );
    for t in ["github.token", "GITHUB_TOKEN"] {
        assert!(!job.contains(t), "cloud-rls names `{t}`; a local database needs no token");
    }
    let lines: Vec<&str> = job.lines().collect();
    let envs: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].trim_start() == "env:" || lines[i].trim_start().starts_with("env: "))
        .collect();
    assert_eq!(envs.len(), 1, "cloud-rls has one env block, the job's: {:?}", envs.iter().map(|&i| lines[i]).collect::<Vec<_>>());
    assert_eq!(lines[envs[0]], "    env:", "cloud-rls's one env block is job-level, one key per line");
    let keys: Vec<&str> = lines[envs[0] + 1..]
        .iter()
        .take_while(|l| l.starts_with("      "))
        .map(|l| l.trim().split(':').next().unwrap_or(""))
        .collect();
    assert_eq!(keys, ["SUPABASE_CLI_VERSION", "SUPABASE_CLI_SHA256"], "cloud-rls's env holds exactly the two CLI pins");
    // Shell code only: no comment, no step name, no trailing comment.
    let trailing = regex::Regex::new(r"\s+#.*$").unwrap();
    let code: Vec<String> = job
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && !l.starts_with("- name:") && !l.starts_with("name:"))
        .map(|l| trailing.replace(l, "").into_owned())
        .collect();
    let invokes = regex::Regex::new(r#"(?:^|[\s;&|(/"'])supabase"?(?:\s|$)"#).unwrap();
    let calls: Vec<(usize, &String)> = code.iter().enumerate().filter(|(_, l)| invokes.is_match(l)).collect();
    assert!(calls.len() >= 3, "expected the CLI's --version, db start and test db, found {calls:?}");
    for (_, l) in &calls {
        assert!(l.contains("--workdir cloud"), "every supabase call takes --workdir cloud: {l}");
    }
    assert!(calls.iter().any(|(_, l)| l.contains("--version")), "the CLI reports its version: {calls:?}");
    let sha = code.iter().position(|l| l.contains("sha256sum -c")).expect("cloud-rls checks the CLI with sha256sum -c");
    assert!(sha < calls[0].0, "sha256sum -c must come before the CLI's first use: {}", calls[0].1);
    let scripts: Vec<usize> = job.match_indices("scripts/ci/").map(|(i, _)| i).collect();
    assert!(scripts.len() >= 2, "cloud-rls runs scripts/ci/supabase-images.sh before and after the suite");
    for i in scripts {
        assert!(job[..i].ends_with("bash "), "a scripts/ci/ call is `bash scripts/ci/...`, never a bare path: {}", job[i..].lines().next().unwrap_or(""));
    }
    assert!(!job.contains(r"scripts\ci"), "cloud-rls is bash on Linux: no Windows paths");
    // T4 (D2): every image is pinned by digest. `baseline` saves the runner's own images, `pull`
    // fetches the locked digests before the CLI could pull anything, and `verify` (not `list`)
    // fails the job when an image new since the baseline is not locked, even after a red suite.
    let at = |needle: &str| -> usize {
        let hits: Vec<usize> = code.iter().enumerate().filter(|(_, l)| l.contains(needle)).map(|(i, _)| i).collect();
        assert_eq!(hits.len(), 1, "cloud-rls runs `{needle}` exactly once: {hits:?}");
        hits[0]
    };
    let order = [
        at("bash scripts/ci/supabase-images.sh baseline"),
        at("bash scripts/ci/supabase-images.sh pull"),
        at("supabase --workdir cloud db start"),
        at("supabase --workdir cloud test db"),
        at("bash scripts/ci/supabase-images.sh verify"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "cloud-rls order is baseline, pull, db start, test db, verify: {order:?}");
    assert!(!job.contains("supabase-images.sh list"), "`verify` replaces `list`: it diffs and fails, `list` only prints");
    let verify = steps.iter().find(|s| s.contains("supabase-images.sh verify")).expect("a verify step");
    assert_eq!(ifs(verify), ["always() && needs.changes.outputs.code != 'false'"], "verify runs even after a red suite: {verify}");
    let lock = std::fs::read_to_string(root().join("cloud/supabase/tests/images.lock")).expect("cloud/supabase/tests/images.lock");
    let pin = regex::Regex::new(r"^[a-z0-9./_-]+:[A-Za-z0-9._-]+@sha256:[0-9a-f]{64}$").unwrap();
    let pins: Vec<&str> = lock.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#')).collect();
    assert!(!pins.is_empty(), "images.lock names no image");
    for l in &pins {
        assert!(pin.is_match(l), "images.lock: every line is repo:tag@sha256:<digest>, got `{l}`");
    }
    for repo in ["supabase/postgres:", "supabase/pg_prove:"] {
        assert!(pins.iter().any(|l| l.contains(repo)), "images.lock pins the {repo} image the suite needs");
    }
}

/// Security leftovers R1 (plan 2026-11-11): `cloud-rls` runs the Security Advisor on the same local
/// database after the pgTAP suite, and a warning fails the job. The advisor line is pinned whole, so
/// nothing after its flags (`|| true`, `; exit 0`, `&& …`) can let a warning through, `--fail-on`
/// cannot drift to `error`, and no `continue-on-error` softens the job. It runs under pgTAP's own
/// condition, after the suite and before `verify`, so an image it pulls is still judged against
/// `images.lock`.
#[test]
fn the_rls_job_runs_the_security_advisor_after_the_suite_and_fails_on_warn() {
    let c = workflow("ci.yml");
    let job = job_block(&c, "cloud-rls");
    let advisor = "run: supabase --workdir cloud db advisors --type security --level warn --fail-on warn --output-format text";
    // Shell code only, as the shape test above reads it: no comment, no step name, no trailing comment.
    let trailing = regex::Regex::new(r"\s+#.*$").unwrap();
    let code: Vec<String> = job
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && !l.starts_with("- name:") && !l.starts_with("name:"))
        .map(|l| trailing.replace(l, "").into_owned())
        .collect();
    let at = |needle: &str| -> usize {
        let hits: Vec<usize> = code.iter().enumerate().filter(|(_, l)| l.contains(needle)).map(|(i, _)| i).collect();
        assert_eq!(hits.len(), 1, "cloud-rls has exactly one code line with `{needle}`: {hits:?}");
        hits[0]
    };
    let line = at("db advisors");
    assert_eq!(code[line], advisor, "the advisor line is exactly R1's, with nothing after its flags");
    let (suite, verify) = (at("supabase --workdir cloud test db"), at("bash scripts/ci/supabase-images.sh verify"));
    assert!(suite < line && line < verify, "the advisor runs after `test db` and before `verify`: {suite}, {line}, {verify}");
    let steps: Vec<&str> = job.split("\n      - ").skip(1).collect();
    let ifs = |s: &str| -> Vec<String> {
        s.lines().map(str::trim).filter_map(|l| l.strip_prefix("if:")).map(|v| v.trim().to_string()).collect()
    };
    let step = steps.iter().find(|s| s.contains("db advisors")).expect("an advisor step");
    let pgtap = steps.iter().find(|s| s.contains("supabase --workdir cloud test db")).expect("the pgTAP step");
    assert_eq!(ifs(pgtap).len(), 1, "the pgTAP step carries one if: {pgtap}");
    assert_eq!(ifs(step), ifs(pgtap), "the advisor step's one if is pgTAP's: {step}");
    assert!(!job.contains("continue-on-error"), "cloud-rls must not soften a failure with continue-on-error:\n{job}");
}

// --- site.yml: publishing knowlu.com without a release (v0.4.1 pricing, note D15, T10) ---------
//
// `release.yml`'s Pages step replaces the whole site, and `site/releases/` (the installer,
// `Knowlu-setup.exe`, `latest.json`) exists only in the build's artifact, never in git. So a deploy
// from a checkout takes the installer and the updater's manifest off knowlu.com. `site.yml` is the
// one way to publish a new terms page between releases: by hand, from `main`, never beside a release,
// with that Release's files restored first and the privacy page unchanged since its tag.

/// site.yml's code: every line but a whole-line comment, so a comment that names a command can
/// neither satisfy a pin nor trip one.
fn site() -> String {
    let text = workflow("site.yml");
    let code: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with('#')).collect();
    code.join("\n") + "\n"
}

/// The one job's steps, each from its `- ` to the next step.
fn site_steps(code: &str) -> Vec<String> {
    let jobs = code.split("\njobs:\n").nth(1).expect("site.yml has a `jobs:` block");
    jobs.split("\n      - ").skip(1).map(String::from).collect()
}

/// The index of the one step that contains `needle`.
fn site_step(steps: &[String], needle: &str) -> usize {
    let hits: Vec<usize> = steps.iter().enumerate().filter(|(_, s)| s.contains(needle)).map(|(i, _)| i).collect();
    assert_eq!(hits.len(), 1, "site.yml: exactly one step contains `{needle}`, found {hits:?}");
    hits[0]
}

/// The step indexes of every deploy, so each guard can be shown to run before all of them.
fn site_deploys(steps: &[String]) -> Vec<usize> {
    let d: Vec<usize> = steps.iter().enumerate().filter(|(_, s)| s.contains("cloudflare/wrangler-action@")).map(|(i, _)| i).collect();
    assert!(!d.is_empty(), "site.yml deploys with cloudflare/wrangler-action");
    d
}

/// A guard is never skipped or softened.
fn assert_unconditional(step: &str) {
    assert!(!step.lines().any(|l| l.trim_start().starts_with("if:")), "a guard step carries no if: {step}");
    assert!(!step.contains("continue-on-error"), "a guard step is never softened: {step}");
}

/// The index, among the step's lines, of the one line that is exactly `line` once trimmed.
fn site_line(step: &str, line: &str) -> usize {
    let hits: Vec<usize> = step.lines().enumerate().filter(|(_, l)| l.trim() == line).map(|(i, _)| i).collect();
    assert_eq!(hits.len(), 1, "site.yml: the step holds the line `{line}` exactly once, found {hits:?}: {step}");
    hits[0]
}

/// The lines of the branch opened by the trimmed line `cond`, up to its `elif`, `else` or `fi`.
fn site_branch<'a>(step: &'a str, cond: &str) -> Vec<&'a str> {
    let at = site_line(step, cond);
    step.lines()
        .skip(at + 1)
        .take_while(|l| {
            let t = l.trim();
            t != "fi" && t != "else" && !t.starts_with("elif ")
        })
        .collect()
}

/// The branch opened by `cond` exits 1 itself, as `site_yml_runs_from_main_only` checks the ref branch.
fn assert_branch_exits(step: &str, cond: &str) {
    let branch = site_branch(step, cond);
    assert!(branch.iter().any(|l| l.trim() == "exit 1"), "the branch of `{cond}` itself exits 1: {branch:?}");
}

/// The lines that name the versioned installer and the three files the updater reads (R2-1, P5),
/// shared by the same-as-live check and the read-back.
const SITE_VERSIONED: &str = r#"versioned=$(basename "$(jq -r '.platforms["windows-x86_64"].url' site/releases/latest.json)")"#;
const SITE_VERSIONED_SET: &str = r#"[ -n "$versioned" ] || exit 1"#;
const SITE_THREE_FILES: &str = r#"for f in latest.json Knowlu-setup.exe "$versioned"; do"#;

#[test]
fn site_yml_is_started_by_hand_only() {
    let code = site();
    let lines: Vec<&str> = code.lines().collect();
    assert_eq!(lines.iter().filter(|l| l.starts_with("on:")).count(), 1, "site.yml has one top-level `on:`");
    let at = lines.iter().position(|l| *l == "on:").expect("site.yml's `on:` is a block, so workflow_dispatch can carry its input");
    let triggers: Vec<&str> = lines[at + 1..]
        .iter()
        .take_while(|l| l.is_empty() || l.starts_with(' '))
        .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
        .map(|l| l.trim().trim_end_matches(':'))
        .collect();
    assert_eq!(triggers, ["workflow_dispatch"], "site.yml is started by hand and by nothing else");
}

#[test]
fn site_yml_runs_from_main_only() {
    let code = site();
    let steps = site_steps(&code);
    let main = site_step(&steps, "refs/heads/main");
    assert_eq!(main, 0, "the ref check is the first step, before anything is read or deployed");
    let s = &steps[main];
    assert!(s.contains("${{ github.ref }}"), "the check reads github.ref: {s}");
    assert!(s.contains("!= \"refs/heads/main\"") && s.contains("exit 1"), "any ref but refs/heads/main fails the run: {s}");
    // The `exit 1` must be the ref branch's own, never only the deploy_branch `case`'s below it.
    let (_, after) = s.split_once("if [ \"$REF\" != \"refs/heads/main\" ]; then").expect("the ref check is `if [ \"$REF\" != \"refs/heads/main\" ]; then`");
    let branch: Vec<&str> = after.lines().take_while(|l| l.trim() != "fi").collect();
    assert!(branch.iter().any(|l| l.trim() == "exit 1"), "the wrong-ref branch itself exits 1: {branch:?}");
    assert_unconditional(s);
    // A job-level `if:` would skip the run green instead of refusing it.
    let job = code.split("\njobs:\n").nth(1).unwrap();
    assert!(!job.lines().any(|l| l.starts_with("    if:")), "no job-level if: a wrong ref is refused, never skipped");
    assert!(!code.contains("continue-on-error"), "nothing in site.yml is softened");
}

#[test]
fn site_yml_reads_one_tag() {
    let code = site();
    let steps = site_steps(&code);
    assert_eq!(code.matches("gh release ").count(), 2, "exactly two gh release calls: view (the tag) and download (the restore)");
    let view: Vec<&str> = code.lines().filter(|l| l.contains("gh release view")).collect();
    assert_eq!(view.len(), 1, "the latest Release is read once: {view:?}");
    assert!(view[0].contains("gh release view --json tagName"), "with no tag argument, which names the latest Release: {}", view[0]);
    assert_eq!(view[0].trim(), "tag=$(gh release view --json tagName --jq .tagName)", "the exact line, so no tag argument can be added");
    for other in ["git describe", "--latest", "gh api"] {
        assert!(!code.contains(other), "site.yml names the latest a second way: `{other}`");
    }
    // `releases/latest.json` is the updater's own file; any other `releases/latest` is a second way.
    for (i, _) in code.match_indices("releases/latest") {
        let at = &code[i..];
        assert!(at.starts_with("releases/latest.json"), "site.yml names the latest a second way: `{}`", at.lines().next().unwrap_or(at));
    }
    let tag = site_step(&steps, "gh release view");
    assert!(steps[tag].contains("id: tag") && steps[tag].contains(">> \"$GITHUB_OUTPUT\""), "the tag step publishes `tag`: {}", steps[tag]);
    let restore = site_step(&steps, "gh release download");
    let privacy = site_step(&steps, "site/privacy.html");
    for (what, i) in [("the restore", restore), ("the privacy comparison", privacy)] {
        assert!(tag < i, "{what} comes after the tag is read");
        assert!(steps[i].contains("TAG: ${{ steps.tag.outputs.tag }}"), "{what} uses the tag step's value: {}", steps[i]);
    }
    assert!(steps[restore].contains("gh release download \"$TAG\""), "the restore downloads that tag's Release: {}", steps[restore]);
}

#[test]
fn site_yml_refuses_a_newer_tag_or_a_running_release() {
    let code = site();
    let steps = site_steps(&code);
    let checkout = site_step(&steps, "actions/checkout@");
    assert!(
        code.contains("git ls-remote --tags origin") || steps[checkout].contains("fetch-depth: 0"),
        "the tags come from the remote: checkout's default depth of 1 fetches none, and the check would pass on nothing: {}",
        steps[checkout]
    );
    assert!(!steps[checkout].contains("fetch-depth: 1"), "fetch-depth: 1 fetches no tags: {}", steps[checkout]);
    let newer = site_step(&steps, "--sort=v:refname");
    let sort: Vec<&str> = code.lines().filter(|l| l.contains("--sort=v:refname")).collect();
    assert_eq!(sort.len(), 1, "one version-sorted tag list: {sort:?}");
    assert!(sort[0].contains("'v*'"), "every v* tag is compared: {}", sort[0]);
    assert!(sort[0].contains("git tag --list") || sort[0].contains("git ls-remote --tags origin"), "the list is git's own: {}", sort[0]);
    assert!(sort[0].contains("tail -n 1"), "ascending version order, so the newest is the last line: {}", sort[0]);
    assert!(steps[newer].contains("steps.tag.outputs.tag") && steps[newer].contains("exit 1"), "a tag newer than the Release's stops the run: {}", steps[newer]);
    let running = site_step(&steps, "gh run list");
    let list: Vec<&str> = code.lines().filter(|l| l.contains("gh run list")).collect();
    assert_eq!(list.len(), 1, "one run lookup: {list:?}");
    assert!(list[0].contains("--workflow release.yml"), "the lookup reads release.yml's runs: {}", list[0]);
    assert!(list[0].contains("select(.status != \"completed\")"), "queued, waiting and in-progress runs all count: {}", list[0]);
    assert!(steps[running].contains("exit 1"), "a release run that is not completed stops the run: {}", steps[running]);
    // Which way each comparison points: a flipped `!=` would refuse every good run and pass every bad one.
    for (i, cond) in [(newer, "if [ \"$newest\" != \"$TAG\" ]; then"), (running, "if [ \"$open\" != \"0\" ]; then")] {
        assert!(steps[i].lines().any(|l| l.trim() == cond), "the guard's condition is exactly `{cond}`: {}", steps[i]);
    }
    let restore = site_step(&steps, "gh release download");
    for (what, i) in [("the tag check", newer), ("the run check", running)] {
        assert_unconditional(&steps[i]);
        assert!(i < restore, "{what} runs before the restore");
        for d in site_deploys(&steps) {
            assert!(i < d, "{what} runs before the deploy");
        }
    }
}

#[test]
fn site_yml_permissions_are_exactly_read_only() {
    let code = site();
    let perms: Vec<&str> = code.lines().filter(|l| l.trim_start().starts_with("permissions:")).collect();
    assert_eq!(
        perms,
        ["    permissions: { contents: read, actions: read }"],
        "one permissions line, the job's: contents to read the Release, actions to see release.yml's runs"
    );
    assert!(!code.contains("id-token"), "no id-token: the `release` environment is the signing credential's subject, and this job never mints a token");
}

#[test]
fn site_yml_has_a_concurrency_group_and_its_own_environment() {
    let code = site();
    let (head, jobs) = code.split_once("\njobs:\n").expect("site.yml has a `jobs:` block");
    let job_keys: Vec<&str> = jobs.lines().filter(|l| regex::Regex::new(r"^  [a-z-]+:\s*$").unwrap().is_match(l)).collect();
    assert_eq!(job_keys.len(), 1, "site.yml has one job: {job_keys:?}");
    let lines: Vec<&str> = head.lines().collect();
    let at = lines.iter().position(|l| *l == "concurrency:").expect("site.yml has a workflow-level concurrency: block");
    let group = lines[at + 1..]
        .iter()
        .take_while(|l| l.starts_with(' '))
        .find_map(|l| l.trim().strip_prefix("group:"))
        .map(str::trim)
        .expect("the concurrency block names a group");
    assert!(group.contains("site"), "the group is site.yml's own: {group}");
    for name in all_workflows().into_iter().filter(|n| n != "site.yml") {
        assert!(!workflow(&name).contains(&format!("group: {group}")), "{name} shares site.yml's concurrency group {group}");
    }
    let envs: Vec<&str> = code.lines().filter(|l| l.contains("environment:")).collect();
    assert_eq!(envs, ["    environment: site"], "one environment line, the job's own `site`: main only, behind a required reviewer");
    assert!(!code.contains("environment: release"), "never the release environment: it is the signing credential's subject");
}

#[test]
fn site_yml_restores_the_release_files_first() {
    let code = site();
    let steps = site_steps(&code);
    let restore = site_step(&steps, "gh release download");
    let s = &steps[restore];
    let download: Vec<&str> = s.lines().filter(|l| l.contains("gh release download")).collect();
    assert_eq!(download.len(), 1, "one download: {download:?}");
    for part in ["--dir site/releases", "--pattern '*-setup.exe'", "--pattern 'latest.json'"] {
        assert!(download[0].contains(part), "the download carries `{part}`: {}", download[0]);
    }
    assert!(
        s.lines().any(|l| l.trim_start().starts_with("cp ") && l.trim_end().ends_with(" site/releases/Knowlu-setup.exe")),
        "the installer is copied to the stable Knowlu-setup.exe, as release.ps1 does: {s}"
    );
    assert!(s.contains("installer") && s.contains("exit 1"), "a missing installer stops the run: {s}");
    // Whole: latest.json is there, and the installer it names is the one restored. Whole's branches
    // exit too, so the installer count's branch is pinned by itself.
    for cond in [
        r#"if [ "${#installers[@]}" -ne 1 ]; then"#,
        r#"if [ ! -s site/releases/latest.json ]; then"#,
        r#"if [ "$(jq -r '.platforms["windows-x86_64"].url' site/releases/latest.json)" != "https://knowlu.com/releases/$(basename "${installers[0]}")" ]; then"#,
    ] {
        assert_branch_exits(s, cond);
    }
    assert_unconditional(s);
    for d in site_deploys(&steps) {
        assert!(restore < d, "the restore runs before the deploy");
    }
}

#[test]
fn site_yml_refuses_a_changed_privacy_page() {
    let code = site();
    let steps = site_steps(&code);
    let privacy = site_step(&steps, "site/privacy.html");
    let s = &steps[privacy];
    assert!(s.contains("git diff --quiet \"$TAG\" HEAD -- site/privacy.html"), "the page is compared with the tag's: {s}");
    let cond = "if ! git diff --quiet \"$TAG\" HEAD -- site/privacy.html; then";
    assert!(s.lines().any(|l| l.trim() == cond), "the refusal is on a difference, exactly `{cond}`: {s}");
    assert!(s.contains("exit 1"), "a changed page stops the run: {s}");
    // The step's other branch has its own `exit 1`, so the privacy.html branch's is pinned by itself.
    assert_branch_exits(s, cond);
    // The pilot statement is refused the same way, in the same step (C25, the pilot-privacy amendment).
    assert_branch_exits(s, "if ! git diff --quiet \"$TAG\" HEAD -- site/pilot-privacy.html; then");
    assert_unconditional(s);
    for d in site_deploys(&steps) {
        assert!(privacy < d, "the comparison runs before the deploy");
    }
}

#[test]
fn site_yml_deploys_as_the_release_does() {
    let code = site();
    let steps = site_steps(&code);
    let r = workflow("release.yml");
    // `- uses: x` and a named step's `uses: x` are the same reference.
    let refs = |text: &str| -> Vec<String> {
        uses_lines(text).into_iter().map(|l| l.trim_start_matches("- ").to_string()).filter(|l| l.contains("cloudflare/wrangler-action@")).collect()
    };
    let release_uses = refs(&r);
    assert_eq!(release_uses.len(), 1);
    let release_with = |key: &str| -> String {
        r.lines().map(str::trim).find(|l| l.starts_with(key)).unwrap_or_else(|| panic!("release.yml has no {key}")).to_string()
    };
    let command = release_with("command:");
    assert!(command.contains("--branch main"), "release.yml deploys to the main branch: {command}");
    let deploys = site_deploys(&steps);
    assert_eq!(deploys.len(), 2, "two deploys, one per deploy_branch choice, each with a literal command");
    assert_eq!(code.matches("pages deploy").count(), 2, "no Pages deploy outside the two guarded wrangler-action steps");
    for other in ["pages publish", "pages-action"] {
        assert!(!code.contains(other), "no Pages deploy a second way: `{other}`");
    }
    for (d, branch) in deploys.iter().zip(["main", "preview"]) {
        let s = &steps[*d];
        let uses = refs(s);
        assert_eq!(uses, release_uses, "the same pinned wrangler-action as release.yml");
        let ifs: Vec<&str> = s.lines().map(str::trim).filter(|l| l.starts_with("if:")).collect();
        assert_eq!(ifs, [format!("if: inputs.deploy_branch == '{branch}'")], "the {branch} deploy runs for its own choice only");
        for key in ["apiToken:", "accountId:"] {
            assert!(s.lines().any(|l| l.trim() == release_with(key)), "the {branch} deploy passes {key} as release.yml does: {s}");
        }
        let want = command.replace("--branch main", &format!("--branch {branch}"));
        assert!(s.lines().any(|l| l.trim() == want), "the {branch} deploy runs `{want}`: {s}");
    }
    let (head, _) = code.split_once("\njobs:\n").unwrap();
    let input = head.split_once("      deploy_branch:\n").map(|(_, rest)| rest).expect("workflow_dispatch has a deploy_branch input");
    let input: Vec<&str> = input.lines().take_while(|l| l.starts_with("        ")).map(str::trim).collect();
    for line in ["type: choice", "default: main", "options: [main, preview]"] {
        assert!(input.contains(&line), "deploy_branch carries `{line}`: {input:?}");
    }
    let first = &steps[0];
    assert!(
        first.contains("${{ inputs.deploy_branch }}") && first.contains("main|preview)"),
        "the first step refuses a deploy_branch that neither deploy would take, so a run never ends green with nothing deployed: {first}"
    );
}

#[test]
fn site_yml_never_runs_self_hosted() {
    let raw = workflow("site.yml");
    assert!(!raw.contains("self-hosted"), "site.yml must never run self-hosted");
    assert!(!raw.contains("CI_SELF_HOSTED"), "site.yml must not read the CI switch");
    let code = site();
    let runs: Vec<&str> = code.lines().filter(|l| l.trim_start().starts_with("runs-on:")).map(str::trim).collect();
    assert_eq!(runs, ["runs-on: ubuntu-24.04"], "one GitHub-hosted runner, named literally");
}

/// The `release` environment is the signing credential's OIDC subject, so only release.yml names it
/// or asks for an `id-token`; `site` is site.yml's own. Whole-line comments are set aside, as `site()`
/// sets them aside, because a comment may say what a file never does.
#[test]
fn the_release_environment_is_release_ymls_alone() {
    for name in all_workflows() {
        let text = workflow(&name);
        let code: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with('#')).collect();
        let code = code.join("\n");
        // The mapping form (`environment:` then `name: release`, or `{ name: release }`) names it too,
        // so no other file declares an environment at all; a later one that needs one widens this.
        if name != "release.yml" && name != "site.yml" {
            assert!(
                !code.lines().any(|l| l.trim_start().starts_with("environment:")),
                "{name} declares an environment: only release.yml and site.yml do, so `release` cannot come in by its mapping form"
            );
        }
        if name != "release.yml" {
            for s in ["environment: release", "id-token"] {
                assert!(!code.contains(s), "{name} holds `{s}`: only release.yml may");
            }
        }
        if name != "site.yml" {
            assert!(!code.contains("environment: site"), "{name} holds `environment: site`: only site.yml may");
        }
    }
}

/// GitHub hands a repository secret to any job whose file names it, in any environment, so the
/// file is what keeps the updater's key and the signing path's names out of the site job.
#[test]
fn site_yml_names_two_secrets_and_no_variable() {
    let code = site();
    let re = regex::Regex::new(r"secrets\.([A-Za-z0-9_]+)").unwrap();
    let mut names: Vec<&str> = re.captures_iter(&code).map(|c| c.get(1).unwrap().as_str()).collect();
    let references = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names, ["CLOUDFLARE_ACCOUNT_ID", "CLOUDFLARE_API_TOKEN"], "site.yml reads the two Cloudflare secrets and no other");
    let lower = code.to_lowercase();
    assert_eq!(lower.matches("secrets").count(), references, "the word `secrets` appears only in those references: no toJSON(secrets), no inherit");
    for v in ["vars.", "vars["] {
        assert!(!lower.contains(v), "site.yml reads no variable: `{v}`");
    }
    for s in [
        "AZURE_CLIENT_ID",
        "AZURE_TENANT_ID",
        "AZURE_SUBSCRIPTION_ID",
        "TAURI_SIGNING_PRIVATE_KEY",
        "TS_ENDPOINT",
        "TS_ACCOUNT",
        "TS_PROFILE",
        "RELEASE_AUTHENTICODE",
    ] {
        assert!(!code.contains(s), "site.yml names nothing on the signing path: `{s}`");
    }
}

/// D3's same as live: for each file the updater reads, knowlu.com's copy against the one about to
/// be published. Same bytes go on; not there (404, or the homepage Pages serves for a missing path)
/// is restored; anything else stops the run, for a person to look at.
#[test]
fn site_yml_refuses_to_change_the_updaters_files() {
    let code = site();
    let steps = site_steps(&code);
    let live = site_step(&steps, "name: same as live");
    let s = &steps[live];
    assert_unconditional(s);
    let restore = site_step(&steps, "gh release download");
    assert!(restore < live, "the check reads the restored files, so it runs after the restore");
    for d in site_deploys(&steps) {
        assert!(live < d, "the check runs before the deploy");
    }
    let missing = r#"if [ "$code" = "404" ] || { [ "$code" = "200" ] && is_html "$live"; }; then"#;
    let same = r#"elif [ "$code" = "200" ] && cmp -s "$live" "site/releases/$f"; then"#;
    let order = [
        SITE_VERSIONED,
        SITE_VERSIONED_SET,
        SITE_THREE_FILES,
        r#"code=$(curl -sS -o "$live" -w '%{http_code}' "https://knowlu.com/releases/$f") || exit 1"#,
        missing,
        same,
        "else",
    ];
    let at: Vec<usize> = order.iter().map(|l| site_line(s, l)).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "the lines come in this order: {order:?}: {s}");
    for cond in [missing, same] {
        let branch = site_branch(s, cond);
        assert!(branch.iter().any(|l| l.contains("echo")), "the branch of `{cond}` logs the file: {branch:?}");
        assert!(!branch.iter().any(|l| l.contains("exit")), "the branch of `{cond}` goes on: {branch:?}");
    }
    assert_branch_exits(s, "else");
    assert!(s.lines().any(|l| l.trim_start().starts_with("is_html()")), "is_html is defined in the step: {s}");
    for start in ["<!doctype html", "<html"] {
        assert!(s.contains(start), "is_html knows `{start}`: {s}");
    }
}

/// D8c: the run publishes main's tip, never an older commit of main.
#[test]
fn site_yml_publishes_mains_tip() {
    let code = site();
    let steps = site_steps(&code);
    let tip = site_step(&steps, "name: mains tip");
    let s = &steps[tip];
    assert_unconditional(s);
    assert!(!s.contains("refs/heads/main") && !s.contains("${{"), "the check reads git and the runner's own GITHUB_SHA: {s}");
    let checkout = site_step(&steps, "actions/checkout@");
    let restore = site_step(&steps, "gh release download");
    assert!(checkout < tip && tip < restore, "the check runs after the checkout and before the restore");
    for d in site_deploys(&steps) {
        assert!(tip < d, "the check runs before the deploy");
    }
    assert_branch_exits(s, r#"if [ "$(git rev-parse origin/main)" != "$GITHUB_SHA" ]; then"#);
}

/// D8e: after the live deploy, knowlu.com serves the three files the run published, byte for byte,
/// within about a minute, or the run fails.
#[test]
fn site_yml_reads_back_what_it_published() {
    let code = site();
    let steps = site_steps(&code);
    let back = site_step(&steps, "name: read back");
    assert_eq!(back, steps.len() - 1, "the read-back is the file's last step");
    let s = &steps[back];
    assert!(!s.contains("continue-on-error"), "the read-back is never softened: {s}");
    let ifs: Vec<&str> = s.lines().map(str::trim).filter(|l| l.starts_with("if:")).collect();
    assert_eq!(ifs, ["if: inputs.deploy_branch == 'main'"], "the read-back runs after the main deploy, as that deploy does");
    for d in site_deploys(&steps) {
        assert!(d < back, "the read-back runs after the deploy");
    }
    let same = r#"if [ "$code" = "200" ] && cmp -s "$live" "site/releases/$f"; then"#;
    let all_three = r#"if [ "$matched" = "3" ]; then"#;
    let order = [
        SITE_VERSIONED,
        SITE_VERSIONED_SET,
        "for attempt in 1 2 3 4 5 6; do",
        "matched=0",
        SITE_THREE_FILES,
        r#"code=$(curl -sS -o "$live" -w '%{http_code}' "https://knowlu.com/releases/$f") || code=000"#,
        same,
        "matched=$((matched + 1))",
        all_three,
        "exit 0",
    ];
    let at: Vec<usize> = order.iter().map(|l| site_line(s, l)).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "the lines come in this order: {order:?}: {s}");
    assert!(!site_branch(s, same).iter().any(|l| l.contains("exit")), "a matching file is counted; it never ends the try alone: {s}");
    assert!(site_branch(s, same).iter().any(|l| l.trim() == "matched=$((matched + 1))"), "a file is counted only when it matches: {s}");
    assert!(site_branch(s, all_three).iter().any(|l| l.trim() == "exit 0"), "only all three files matching passes: {s}");
    assert!(s.lines().any(|l| l.trim() == "sleep 10"), "the tries are about ten seconds apart: {s}");
    assert_eq!(s.matches("|| exit 1").count(), 1, "a failed read is a miss and is tried again; only the name guard exits on failure: {s}");
    let last = s.lines().map(str::trim).filter(|l| !l.is_empty()).last();
    assert_eq!(last, Some("exit 1"), "no try matched: the step's last line fails the run: {s}");
}
