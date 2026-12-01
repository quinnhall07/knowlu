PASS WITH FIXES

# Review: the v0.4.1 release record (docs only), 2026-12-01

Reviewer, spec/plan mode, one round. Diff: `git diff origin/main...HEAD` on `docs/v0.4.1-released`, one
commit, five files: `HANDOFF.md`, `docs/plans/2026-11-19-v041-pricing-plan.md`,
`docs/specs/2026-11-19-v041-pricing-design.md`, `docs/reference/price-change.md`, `docs/reference/app.md`.
Nothing on the contract list is touched.

## What was checked, and held

Each added sentence was read against the lane's private ledger (the production rows from 2026-11-30 22:32
local to the end), `gh` (the failed site run, the `release` environment's deployment rule, the v0.4.1
Release, PR #91's merge), `.github/workflows/site.yml`, `release.yml` and `engine/tests/workflows.rs`.
These hold, with local dates at UTC-6:

- PR #91 merged 2026-11-30 local (05:40 UTC on 12-01) as `de2c354d`; the tag `v0.4.1` points at that commit;
  the Release was created and published 2026-12-01 local.
- Production read on 2026-11-30 equalled the 2026-11-21 read; 42 SQL migrations in the repository and none
  added by the lane; 2 accounts, both Quinn's.
- Quinn's old-price subscription: comp grant, then cancelled. The live endpoint's six events, the two new
  prices, the old ones archived (Quinn's word in the ledger). Quinn answered yes to the note's §8 items 11
  and 12 on 2026-11-30, before step 10b.
- Two price variables set, four functions deployed from the merge commit at 05:52 UTC on 12-01.
- The pre-tag proof: an old build refused with the update sentence, the offer at both prices and terms
  2026-11-21, both live checkout pages read, the trial, Knowlu's confirmation, the reminder about 2 minutes
  after the move to 24 hours, the cancel read back `canceled`, `DELETE /account` 200.
- Link's two mails, no mail from Stripe itself, Stripe's trial-reminder email off, the promotion code kept
  active for the pilot against the checklist.
- After the tag: the subscribed and terms pages, `latest.json` at 0.4.1, the old price variables unset on
  both projects; no v0.4.0 install watched.
- Step 12: Quinn's written acceptance, one statement on production, read back 2 accounts stamped and 2 new
  `tos` rows.
- Step 14: the run failed before any step with GitHub's environment-protection rejection; the `release`
  environment's one deployment rule is a `v*` tag rule; `site.yml` declares `environment: release` at job
  level and a pin (`workflows.rs:751-769`) holds that, so (d)'s "with its pins" is right. The "what the
  signing credential trusts" reason matches `release.yml:146-157`.
- Public-repository rule: the diff holds no local path, email address, account, customer, subscription,
  price, project or run id, no promotion code or discount, no school, no receipt text. Commit shas only.
- CLAUDE.md's two rules: no single-user assumption added; no fixture touched. `CLAUDE.md` and `VISION.md`
  are not in the diff and no rule changes.
- LF endings in all five files; `git diff --check` is clean.

## Findings

### Important

**I1. `HANDOFF.md:95` and `docs/reference/price-change.md:38` say knowlu.com publishes "only with a tag" / "only
with a release"; price-change.md's Recovery (`:160`, `:187`) still names `site.yml` first, with no caveat.**
The hand restore (`price-change.md:188-194`, `app.md:309`) is documented for exactly "only if `site.yml` cannot
run", which is now always true. Failing scenario: a hand `wrangler` deploy takes the installer and
`latest.json` off knowlu.com before v0.4.2; the reader of HANDOFF concludes only a tag can bring them back,
and either cuts a release that is not ready or re-runs v0.4.1's `publish` job. That is forbidden, and its
artifact expires 7 days after the tag. Replacements:

- `HANDOFF.md:95-96`: "Until that is fixed, a changed page reaches knowlu.com only with a tag, the page step of
  `docs/reference/price-change.md` cannot run, and a lost installer or `latest.json` comes back only by that
  page's hand restore, on Quinn's word."
- `price-change.md:38`: "Until that is fixed, step 5's two page runs cannot start, a changed page reaches
  knowlu.com only with a release, and the Recovery below is the hand restore alone."
- `price-change.md:160-161` and `:187`: add after "`site.yml` again" the words "(not before v0.4.2: it cannot
  start yet, see step 0)".

**I2. `README.md:73-75` (outside the diff, public) still reads "A price change needs no release:
`.github/workflows/site.yml` ... publishes `site\` alone".** That is false until (d) ships. Failing scenario:
a contributor plans a terms or price change on that sentence and finds the run rejected. Replacement: append
"(Not yet: until v0.4.2 gives `site.yml` its own environment, GitHub refuses it from `main`, and a page
change ships with a release; `HANDOFF.md` §1.)"

### Minor

**M1. `HANDOFF.md:39-40`, "since then released builds and production's billing functions sell these prices".**
The functions sold the new prices from the deploy on 2026-11-30 local. The proof's live trial ran before the
tag, and line 131 says so. Replacement: "The switch was v0.4.1: production's billing functions sell these
prices since their deploy on 2026-11-30, and released builds since the tag on 2026-12-01; the live checkout
page says ..."

**M2. `HANDOFF.md:88-89`, "What the proof left on production: ... and Quinn's comp grant".** The grant came
from the step before the re-count, not from the proof. The list also leaves out the webhook event rows and
whatever Link keeps (plan, "What stays"). Failing scenario: a cleanup of "what the proof left" revokes the
grant and ends Quinn's own access. Replacement: "What the proof left on production: one deletion tombstone,
the deleted account's consent rows with no account id, its webhook event rows, one live Stripe customer, and
whatever Link keeps. Quinn's comp grant, made before the proof for Quinn's own account, stays."

**M3. `HANDOFF.md:82`, "§8 D passed".** This is only partly supported. CI's line read 2 tallies against the
plan's "0 tallies", and the ledger records that as loose wording ("0 other" is the gate). Replacement: "§8 D
passed (CI read 2 tallies, main's line from before the lane, and 0 other), then the tag".

**M4. `HANDOFF.md:94`, "tried 2026-12-01 against the preview branch".** The run was dispatched from `main` with
`deploy_branch` = `preview`. As written, it reads as a run from a branch called preview. Replacement: "tried
2026-12-01 from `main` with `deploy_branch` = `preview`".

**M5. `HANDOFF.md:22` and `:33-34`.** §1 still opens on "v0.4.0 is released", and the v0.4.0 block says
`latest.json` "reads 0.4.0", in the present tense. A fresh session reads the wrong current version. Replacement
at `:34`: "reads 0.4.0 (0.4.1 since 2026-12-01, below)". Better still, add a v0.4.1 banner line above `:22`.

**M6. `HANDOFF.md:12-14`.** The refresh header's list of edited lines leaves out the "After the merge and after
the tag" bullet ("both are now due", `:126`). Add ", and the after-the-tag bullet's heading" before "and the
Production sub-bullet".

**M7. `HANDOFF.md:108`, (d)'s sizing.** Contract is the right size, but "a publishing workflow" is not one of
CLAUDE.md's triggers. The real ones are these: `site.yml` publishes the privacy page and the updater's
`latest.json` (a release's files), and the change moves it off the environment that is the signing
credential's OIDC subject. The move also gives up the design note's D15 reason for `release`: a reviewer added
there gates the site too (`site.yml:46-47`). Replacement: "It publishes the privacy page and the updater's
files and leaves the environment the signing credential trusts, so it is Contract size; its note says whether
the `site` environment carries the same reviewer rule as `release`."

**M8. `docs/specs/2026-11-19-v041-pricing-design.md:711-716` (D15).** It still says `site.yml` declares
`environment: release`, and only §8 carries a 2026-12-01 marker. D15 itself foresaw the failure: "a deployment
rule ... that admits only tags would refuse `site.yml`". Add after `:716`: "*Marker 2026-12-01:* that rule
exists and refused the first run; Quinn ruled `site.yml` gets its own `site` environment in v0.4.2
(`HANDOFF.md` §1)."

## Outside the diff, for Quinn

`HANDOFF.md:209` and `:727` still carry the production Supabase project ref. This predates the diff, and the
2026-11-30 scrub did not cover it. It is not a secret, but it is an identifier in a public repository.
Recommend it reads "the PROD ref" as `price-change.md` writes it, in a later docs pass.

## Verdict

PASS WITH FIXES: I1 and I2 before merge; M1 to M8 in the same commit if cheap, otherwise with the HANDOFF
shortening that is now due.
