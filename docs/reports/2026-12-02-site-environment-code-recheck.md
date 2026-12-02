PASS

# Final review: ci/site-environment

**Verdict:** PASS. All four round-1 findings are closed. One Minor gap is left in the area I2 covered, and nothing Important or Critical is open.

**What I checked:** the diff `origin/main...HEAD` in ``. The branch has three commits: 7b27d6a8, 10a468e7 and 637971e1.
- 637971e1 changes only `engine/tests/workflows.rs` (+19/-1).
- `git diff 10a468e7 HEAD` shows only that file changed, so `.github/workflows/site.yml` is the same as the green commit.

## Round-1 findings

### I1: closed
At `workflows.rs:851`, `assert_branch_exits(s, cond)` now runs on the `site/privacy.html` condition (line :847).
- `site_branch` reads `site.yml:133-134` up to the `fi` at :135. That range contains `exit 1`.
- If the `exit 1` at :134 is deleted, the branch is just the echo and the test fails.
- The assertions at :846, :848 and :849 are unchanged.

### I2: closed
The `order` list at `workflows.rs:1050-1061` now includes `matched=0`, `matched=$((matched + 1))` and `if [ "$matched" = "3" ]; then` ahead of `exit 0`. Because `site_line` requires each line exactly once, the check accepts only one counter and one `exit 0`.
- `:1064`: the `same` branch holds no `exit`. This closes the reviewer's first rewrite, where `exit 0` sits inside the branch.
- `:1065`: the all-three branch (`site.yml:227-229`) holds `exit 0`. This closes the second rewrite, where `matched` is dropped.

### M1: closed
`workflows.rs:828` adds `if [ "${#installers[@]}" -ne 1 ]; then` to the `assert_branch_exits` loop.
- Its branch is `site.yml:153-154`, which contains `exit 1`.
- The assertion at :824 is kept.

### M2: closed
In `the_release_environment_is_release_ymls_alone`, `workflows.rs:928-933` now fails if any workflow other than `release.yml` or `site.yml` has a non-comment line starting with `environment:`.
- This catches both mapping forms: `environment:` followed by `name: release`, and `environment: { name: release }`.
- A grep of `.github/workflows` finds `environment:` keys only at `release.yml:34`, `release.yml:281` and `site.yml:58`, so the test holds today.
- In site.yml itself, the mapping form is still caught at :804-805, which requires the one environment line to be exactly `    environment: site`.

## Did the fixes break anything?
No.
- Every existing assertion is kept.
- No `#[ignore]` was touched and no fixture bytes changed.
- The diff touches nothing in the engine or app source: no journal, write, sync, credential or ledger path.
- Every condition string the new assertions name appears exactly once in the right step of the current site.yml. So the reported result (`workflows.rs` 32/32, workspace 3471 passed, 3 ignored by design) agrees with what I read in the diff.

## Still open

### Minor: the counter's increment is not pinned inside the matching branch
**Where:** `engine/tests/workflows.rs:1058` and `:1064`, which guard `.github/workflows/site.yml:221-225`.

**What it breaks:** D5 / N5, "a try passes only when all three files match".

**Failing input:** move `matched=$((matched + 1))` from `site.yml:222` to a new line between the `fi` at :225 and the `done` at :226.
- Every file is then counted, so the first try always exits 0 without a single byte matching.
- N5 still passes:
  - the line order holds;
  - the increment appears once;
  - the `same` branch, now only `else`-delimited, holds no `exit`;
  - the all-three branch holds `exit 0`;
  - there is one `|| exit 1`;
  - the last line is `exit 1`.
- Moving the increment into the `else` branch also passes.

This is not something the fix broke; it is a gap the I2 fix leaves.

**Fix:** add one assertion:

```rust
assert!(site_branch(s, same).iter().any(|l| l.trim() == "matched=$((matched + 1))"), "a file is counted only when it matches: {s}");
```

It passes against the current site.yml, needs no workflow change, and can go in a later test-only commit. It does not hold this branch.

---

*Filed by the main session as returned (`contract-reviewer` cannot write files); local folder paths were made repository-relative. The one Minor item above was closed after this re-check by a one-line assertion, in the commit that follows `637971e1`.*
