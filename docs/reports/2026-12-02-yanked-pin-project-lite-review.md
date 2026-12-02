PASS

# Review: pin-project-lite 0.2.17 (yanked) to 0.2.19

- Branch: `fix/yanked-pin-project-lite`, one commit `c4053b15` on `origin/main` `bad3939d` (merge-base confirmed equal to `origin/main`).
- Size: Small. No contract-list file in `git diff --stat` (only `Cargo.lock`).

## What was checked

1. **The diff is one lock entry.** `git diff origin/main HEAD --stat`: `Cargo.lock | 4 ++--`, nothing else. The four lines are the `pin-project-lite` entry's `version` (0.2.17 to 0.2.19) and `checksum`. The entry has no `dependencies` list before or after, so no other crate gained or lost an edge, and no other `[[package]]` entry moved.
2. **Semver-compatible patch, reached only transitively.** 0.2.17 to 0.2.19 is a patch bump within 0.2. No workspace manifest names `pin-project-lite` (`git grep` over `*.toml` finds nothing). `cargo tree -i pin-project-lite --workspace` shows it reached only through `tokio`, `hyper`, `hyper-util`, `reqwest`, `futures-util`, `http-body-util`, `tokio-util`, `tower`, `tower-http` and `tracing`, which in turn come from `tauri`, the tauri plugins, `reqwest` and the rustls stack.
3. **No change needed to `deny.toml` or manifests.** `deny.toml:12` keeps `yanked = "deny"`, which is the setting that caught this; leaving it is correct. No manifest changed.
4. **No OpenSSL.** The bans on `openssl`, `openssl-sys` and `native-tls` (`deny.toml:60-62`) are untouched. The only `openssl` string in `Cargo.lock` is `openssl-probe` (from the rustls native-certs path), present identically on `origin/main` and not touched by this diff.
5. **Advisories.** `cargo deny check advisories` in the worktree: `advisories ok`.

Not run, by instruction: `cargo build`, `cargo test`. The lock change cannot affect warnings or the ignored tests beyond what CI's workspace build will show; CI remains the gate for that.

## Rules 1-7

No single-user assumptions, frozen references, engine or app code, cloud, privacy-page or data-class changes are in the diff. Line endings: the one-file diff keeps `Cargo.lock`'s existing LF. No workflow file changed, so action pinning is unaffected.

## Findings

None.
