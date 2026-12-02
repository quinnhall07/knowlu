FAIL

# v0.4.2 design set: consistency read (2026-12-01)

Reviewer (Opus 5.5), spec/plan mode, one read across five documents written at the same time. No document was edited.

| Key | Document |
|---|---|
| guard | `docs/specs/2026-12-01-second-subscription-guard-design.md` (worktree `v042-guard-note`, r2) |
| b2 | `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md` (worktree `v042-b2-spec`, after r1) |
| site-env | `docs/specs/2026-12-01-site-environment-design.md` (worktree `v042-site-env`, r2) |
| c1 | `docs/specs/2026-12-01-v042-terms-reacceptance-design.md` (worktree `v042-c1-spec`, r1) |
| rejoin | `docs/specs/2026-12-01-rejoin-after-membership-ends-design.md` (worktree `v042-rejoin-note`, r2) |

The check against code was limited to what a finding needed: `_shared/price_catalog.ts` is imported by exactly
`billing-checkout`, `stripe-webhook` and `billing-jobs` (both `handler.ts` and `index.ts` of each), and
`app/static/js/carried/account.js:1-14, 69-72` (the upgrade sheet).

Six findings are Important and seven are Minor. None is Critical.

## Important

### 1. guard and b2 deploy the same three functions, and neither says which goes first
- **guard** §7 ("Where it sits among the releases", "Deploy three functions together"), §10 Production row,
  question 6: `stripe-webhook`, `billing-jobs` and `billing-checkout` go to production "on Quinn's word,
  independent of the v0.4.2 tag", from a commit it does not name.
- **b2** D12 "Decision: the order" (page first, then "the three billing functions go to production from the
  tag's commit"; "A deploy without the page would record a terms version nobody can read"), D19 step 1 (the
  same three to staging from the PR head), §8 Order step 12.
- **The conflict.** B2 moves `TERMS_VERSION` in `_shared/price_catalog.ts:94`, and all three functions bundle that
  file. Here is how it fails:
  - A guard production deploy from `main` after B2 merges and before the tag's site deploy puts the B2 terms
    version live in checkout's offer before the page publishes. Every `auto_renew` row would then record terms
    nobody can read.
  - If the guard merges first and is still waiting for Quinn's word (its questions 4 and 6), B2's tag deploys
    the guard to production with no guard production proof.
  - On staging, each lane's proof deploys the same three functions from its own head, so each can silently
    undo the other's code in the middle of a proof.
- **Fix.**
  - guard §7 and question 6: the guard goes to production only from a `main` commit that does not carry B2's
    `TERMS_VERSION`, which means before B2 merges. Otherwise its production deploy is the v0.4.2 tag's
    billing-function deploy, after the site deploy, and question 4's proof runs after that.
  - guard §8 staging: the staging proof finishes before B2's D19 step 1.
  - b2 D12 order and D19 step 1: name the guard. Deploy from a head that already contains the guard if it has
    merged, and never while the guard's staging proof is running.

### 2. b2 merges on the tag's day, but c1 is built after b2 merges and before the same tag
- **b2** D18 ("merged the same UTC day as the tag where possible, so that its `Effective` date is the day the page
  goes live"), question 10, and the restamp rule.
- **c1** D9 (it branches from `main` after B2 merges; the two are never open side by side), D6 (the email goes at
  least 14 days before the tag), §3 Order.
- **The conflict.** If C1 rides v0.4.2, the tag comes after C1's whole build, review, staging proof and merge,
  and at least 14 days after the email. B2 cannot merge on the tag's day, so [B2 DATE] (Effective, the
  `PRIVACY_VERSION` and `TOS_VERSION`) is days or weeks earlier than the day the page goes live.
- **Fix in b2** (D18 and question 10): when C1 rides the tag, B2 merges first, and the Effective date comes before
  go-live by C1's build time plus the notice period. Say that this gap is accepted: `site.yml` refuses all site
  publishing in between, so nothing else goes out. The other way out is for C1 to slip, as C1's D9 "C1 slips"
  branch describes. Pick one and state it.

### 3. b2's order has no 14-day terms notice; c1 puts one before the tag
- **b2** D12 ("The 14 days' notice ... given by hand ... to Quinn") and §8 Order steps 1 to 14: there is no
  notice step and no timing.
- **c1** D6 (the email goes to every account below the new terms version "at least 14 days before the tag",
  after the text is final; then a count right before the tag) and §3 Order.
- **The conflict.** B2's terms change is material (C1 question 1 recommends yes, and C1 says "B2 D12 assumes"
  it). The terms promise the notice whether or not C1 rides the tag. B2's release order therefore leaves out a
  wait of at least 14 days that C1 puts in front of the same tag.
- **Fix in b2** §8 Order: add a step after T3's terms text is final and at least 14 days before step 11 (the tag).
  The step sends the hand email to every account below [B2 DATE] terms, which on production today means Quinn.
  Cite C1 D6.

### 4. Quinn's terms acceptance: b2 decides it, and c1 puts it to Quinn again
- **b2** D12 ("Quinn's two accounts ... a `tos` consent row and `tos_version`, by Quinn in the SQL editor"), T5
  ("the hand-recorded terms rows"), and D19's read after the tag ("once Quinn records the terms rows"). These are
  unconditional.
- **c1** question 2 (accept in the app if C1 rides the same tag) and D9 "Same tag": D6's notice count takes the
  place of B2's count gate.
- **Fix in b2** D12, T5 and D19: "If C1 rides the same tag and Quinn takes C1's question 2, Quinn accepts in the
  app. The hand-recording and its read after the tag fall away, and count (b) becomes C1 D6's notice count."

### 5. Contract work with no contract-list file: guard skips contract-reviewer; rejoin and site-env use it
- **guard** §10, the Code review row: "No contract-list file changes, so `contract-reviewer` is not required."
- **rejoin** R10 (Contract for money or credentials, so `contract-reviewer` reads T1's and T2's diffs) and §6.
  **site-env** Files (`contract-reviewer` reads both diffs, following T10's and C25's precedent).
- **The conflict.** The same rule is applied two ways. The guard is the lane that cancels subscriptions and
  refunds money.
- **Fix in guard** §10: `contract-reviewer` (Opus, xhigh) reads the diffs of T1 with T2, and of T3, beside
  `reviewer`.

### 6. Three Contract pieces in v0.4.2: guard asks Quinn about the two-piece rule, rejoin assumes past it
- **guard** §7 and question 6: the roadmap lets only v0.4.2 carry two Contract pieces, B2 and C1. The guard stays
  out of the tag so it does not add a third, and it asks Quinn to confirm.
- **rejoin** R10, last bullet: "It rides v0.4.2 even though that release already carries B2 and C1 as its two
  Contract pieces ... that ruling is newer than the roadmap." There is no question to Quinn.
- **c1** header: "v0.4.2's second Contract PR".
- **Fix in rejoin** §8: add a question in the guard's question-6 form. "v0.4.2's tag would carry three Contract
  pieces (B2, C1, rejoin). Does the 2026-11-30 ruling override the roadmap's two-piece limit (`:651-652,
  1202-1207`), or does rejoin take the next tag?" Give a recommendation.

## Minor

### 7. rejoin's refusal sentence names the wrong document once c1 is in
- **c1** D1 (the gate covers terms too) and D9: rejoin's sentence becomes "Accept the terms or privacy update
  first, then choose a plan." in whichever PR lands second.
- **rejoin** R7 ("On `Older`, it answers 'Accept the privacy update first, then choose a plan.'") and §4
  `checkout_sends_nothing_unless_the_privacy_read_is_accepted`. Rejoin is silent on C1's sentence.
- **Fix in rejoin** R7 and the pin: if C1 has merged, use C1's sentence. Without that, a student who owes only
  the terms is told to accept a privacy update that does not exist.

### 8. rejoin's consent mocks and c1's stricter consent read
- **c1** D4: `consent_status_at` treats a 2xx that lacks `tos_version` as a string or null as unreadable. D8's
  retarget list names `app/tests/account.rs`, `scheduler.rs`, `mail_window.rs` and `ui_account_privacy.rs`, but
  not rejoin's `app/tests/membership.rs`.
- **rejoin** §4: the loopback consent replies in `membership.rs` (an Accepted read, an older version) do not say
  they carry `tos_version`.
- **The conflict.** Whichever lands second turns the other's tests red. An older-privacy reply would also read as
  an error rather than `Older`, which inverts what the test asserts.
- **Fix.**
  - rejoin §4: every consent reply carries `privacy_version` and `tos_version`, as `account.rs`'s
    `consent_reply` does (`app/tests/account.rs:1572-1574`).
  - c1 D8 and T1: if rejoin lands first, retarget `app/tests/membership.rs`'s consent replies to carry the
    terms at `TERMS_ASK_VERSION`.

### 9. guard's question 2 points at "the next terms change", which is b2's, and b2 does not know
- **guard** question 2: "If you want this written into the terms, it can join the next terms change."
- **b2** D12 is that change. Its sentence table, and c1's three `TERMS_CHANGES` lines (D2), do not include a
  yearly-duplicate refund.
- **Fix in guard** question 2: name it. The recommendation is the terms version after B2's, because B2's text must
  be final at least 14 days before the tag (C1 D6), and C1's lines are fixed to B2's table.

### 10. guard's "plan sheet in Settings, Membership" contradicts rejoin's reading of the same code
- **guard** §0 (Gap 2: "so does the plan sheet in Settings, Membership (`carried/account.js:204-210`)") and §8 S-a
  step 4.
- **rejoin** R1 and finding 4: that sheet is the upgrade sheet, raised only for an install with no account
  (`account.js:69-72`) and "held back while Settings is the route" (`account.js:9-11`). An ended, attached
  profile has no plan buttons in Settings. The code agrees with rejoin.
- **Fix in guard.**
  - §0: call it the upgrade sheet for an install with no account.
  - S-a step 4: drop the step, or press in rejoin's section if it has landed. That section keeps both buttons off
    for two minutes (R8), so the report states that the section cannot reproduce gap 2 inside the wait.

### 11. b2 asks Quinn something site-env already decides
- **b2** question 10, first half: "run the `site` environment's first proof before B2 merges".
- **site-env** D7 step 2: "No v0.4.2 change to `site/` merges before this: ... the privacy bump (B2)." The order
  is settled there and needs no ruling from Quinn.
- **Fix in b2.** Drop that half of question 10. Make "site-env D7 done" a precondition in §8 Order, before
  step 8 (the merge).

### 12. Terms published without a tag: site-env states it, c1 narrows it, and both edit price-change.md
- **site-env** D4 ("Otherwise terms still publish without a tag (the pricing note, `:735, 1288-1300`)") and
  Files: docs-keeper edits `docs/reference/price-change.md` `:35-43`, `:131-134`, `:143-146`, `:161-162` and
  `:188-195`.
- **c1** D6 ("The page publishes only with that tag, never earlier through `site.yml`" for a material change),
  question 3, and T6, which edits `price-change.md` step 2.
- **The conflict.** The two documents make the same rule two ways, and they edit the same file with no order
  between them.
- **Fix.**
  - site-env D4: "Otherwise price changes and smaller terms changes still publish without a tag. A material
    change publishes only with its tag (C1 D6, if Quinn takes C1's question 3)." Docs-keeper writes it that way.
  - c1 T6: starts after site-env's docs, which follow its D7 and come before B2 merges, and rebases on them.

### 13. Shared documents edited by several lanes with no stated order
- `cloud/supabase/README.md`: guard T4 edits the Billing section (`:162-205`); b2 T2 edits `:40-44`.
- `docs/reference/app.md`:
  - site-env edits `:302-313`;
  - b2 T6 edits `:232-234`;
  - c1 T6 edits `:232-265`;
  - rejoin T3 adds the three commands.
- `HANDOFF.md`: all five lanes edit it.
- Only the order between B2 and C1 is stated.
- **Fix.**
  - guard §7 and b2 T2: each names the other's README section, and whichever merges second rebases.
  - site-env Files and rejoin T3: the same for `app.md`. C1's T6 starts from B2's edit to `:232-234`.

### 14. rejoin's U4 and question 1 rest on b2 and c1 being unwritten
- **rejoin** U4: "Neither B2 nor C1 changes `open_in_browser`. Their notes are not written yet." Question 1's
  recommendation leans on this.
- Both are now written:
  - b2 T4 touches `account.rs:24-25` only.
  - c1 T3 touches `record_consent_at`, `privacy_status`, `consent_status_at`, `privacy_gate`, `PrivacyCache` and
    Accept, not the opener.
  - c1 D9 already plans for rejoin landing before or after C1.
- **Fix in rejoin.** Mark U4 settled, citing b2 D2/T4 and c1 D4/D9, and cite them in question 1.

### 15. site-env's token move makes B2's publish its first test
- **site-env** question 4(a): a new Cloudflare token is saved in `site` and `release` "after this change merges and
  before the v0.4.2 tag". The `release` copy is proved only by a tag's publish, and an environment secret wins
  over the repository's.
- **b2** D12 order (page first; "If the site deploy fails, the functions wait") and §8 steps 11 to 14: Google's
  submission follows the page.
- **The conflict.** The v0.4.2 tag would be the first test of the `release` copy. A wrong token holds B2's
  publication, the billing functions and Google's submission until a publish-only re-run.
- **Fix in site-env** question 4(a): move the `release` copy after the v0.4.2 tag's publish, or name B2's tag as
  the proving publish and the re-run as the fallback.

## Checked and consistent

- B2 before C1 and never open side by side, and the shared files (`account.rs`, `reconsent.js`), are the same in
  b2 D12 and c1 D9.
- C1's hold and leave lines are word for word b2 D17's lines 10 and 11.
- b2 D13's consents check holds for C1's `tos` rows.
- Rejoin's citations of the guard (G2 `:97-101`, §4 `:456`, §6 item 4 `:515-517`, §7 `:542-545`, §8 `:604, 636`,
  §10 `:719-721`) match guard r2.
- No two lanes edit the same code file without an order. The `generate_handler!` change is rejoin's alone. The
  privacy and pilot-privacy refusal in site-env D4 matches b2 D18's assumption, and site-env D7 runs before B2
  merges in both documents.
