PASS

# Re-review (round 2): the v0.4.2 handoff update

Branch `docs/v042-handoff-after-smalls`, diff `git diff origin/main...HEAD` (origin/main at `64e6b302`), fix commit `bd126f6e`,
round-1 report `docs/reports/2026-12-02-v042-handoff-update-review.md` (`ca8203bb`). This is docs only. No file on the contract
list is touched (HANDOFF.md, cloud/supabase/README.md, docs/specs/2026-11-17-v0.4.0-new-ui-design.md, and the round-1 report).

## Round-1 findings

- **M1, closed.** HANDOFF.md:44 now says the fix for (c) is "being fixed in a local worktree (`fix/v042-utc-day-slices`, not pushed,
  no PR; two local commits, at `ed7842a7` on 2026-12-02, cover only the settings period end)". I checked each part:
  - `git log origin/main..fix/v042-utc-day-slices` shows two commits, `20453717` and `ed7842a7`.
  - `git branch -r` has no remote branch for it.
  - The commit time is 2026-12-01T19:51-06:00, which is 2026-12-02 in UTC. That matches the block's "dates are UTC".
  - The branch diff touches `pages/settings.js`, `app/tests/ui_settings.rs` and the t16, t18 and t19 fixture envelopes. It does
    not touch `carried/deck.js` or `carried/mail.js`, so "cover only the settings period end" is accurate.

  The fixer's correction of the round-1 premise was right: the branch had gained commits since round 1. The line no longer says
  "in flight", so it no longer clashes with the "not started" heading.
- **M2, closed.** HANDOFF.md:23 now names `docs/plans/2026-11-21-v04x-to-v050-roadmap.md`, its v0.4.2 row and its table, as the
  source of the ids.
- **M3, closed.** HANDOFF.md:34-35 adds "Left before the tag". Its list (P-1, X-1, H-08, C17, C18, C21, C3, C4, M-02's wording,
  SA-05; C1) matches the roadmap's v0.4.2 row at :607, and "roadmap 5.8" exists (:1182). The fixer changed the wording so it names
  #102, #106 and #104 instead of the letters (a), (b) and (d). That is better: the old letters clashed with the follow-up letters,
  and follow-up (d) is a flake, not a gate. It agrees with the status note on the "First in v0.4.2" bullet (:136) and with
  follow-up (g).
- **M4, closed.** README.md:211 now says "pwsh 7 or bash: Windows PowerShell 5.1 has no `&&`". The commands are unchanged. I
  checked them again against `.github/workflows/ci.yml`: deno check at :155, deno lint at :158, deno test at :171 (flags identical),
  and the mail step chained with `&&`, which the workflow's own comment explains.

## Anything new from the fixes

Nothing new. `git diff --check origin/main...HEAD` is clean, and none of the three edited files has a CR byte. The fixes change
only the four places named above. No design text, section 3's order or the RESUME line moved.

## Still open, for the controller

- HANDOFF.md:44 points to a branch that exists only on this machine. If `fix/v042-utc-day-slices` is pushed, opened as a PR or
  dropped before this branch merges, line 44 is out of date. **Recommendation:** just before merging, run
  `git log origin/main..fix/v042-utc-day-slices` and `git branch -r`. If either result has changed, update that one clause, or
  name the PR number once one exists. This does not block a PASS.
