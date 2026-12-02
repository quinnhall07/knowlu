# The way back after a membership ends: build plan

**Status:** r3, 2026-12-02. Round 1 is applied: the review
(`docs/reports/2026-12-02-rejoin-plan-review.md`, PASS WITH FIXES) and its fact-check, each listed at the end under
"What round 1 changed". The re-review (`docs/reports/2026-12-02-rejoin-plan-rereview.md`, PASS, three minor fixes) is applied as well, and
Quinn answered section 10's two questions on 2026-12-02. There is no third round.

Planner (Opus 5.5, xhigh). **Size: Contract** (the note's R10, `docs/specs/2026-12-01-rejoin-after-membership-ends-design.md:290-311`):
it adds a new way into checkout, and it reads and refreshes the vault's session. It edits no file on the contract list.

**What this builds.** It builds that design note (called "the note" below) exactly as decided: R1 to R11, its tests
(§4), its staging proof (§5), its tasks and ledger (§6), and its place after the guard (R11). Quinn answered the
note's four questions on 2026-12-02. Each answer is now the line under its question in the note's §8 (`:596`,
`:605`, `:616`, `:634`). §1 here says what each answer changes.

**Where this was read.** In worktree `v042-rejoin-note`, branch `docs/v042-rejoin-plan`, cut from `origin/main` after
the merges of 2026-12-02 (`HANDOFF.md:23-32`). The note was read at `d550ea45`. Since then, seven merges moved app
files (#99, #100, #101, #108, #111, #117, #118; #99 edited `kit.js` and #108 `app/Cargo.toml`), by round 1's
fact-check (`git log --first-parent --name-only d550ea45..docs/v042-rejoin-plan -- app`), and two moved the billing
functions (#97, #107). I re-read every line this plan relies on, and §2 lists the note's cites that moved.
`app/src/account.rs` has not changed: no PR since `d550ea45` edits a contract-list file (`HANDOFF.md:23`), and the
lines I re-read still match. I had no shell, no Stripe and no staging read.

**The money-back amendment draft.** `docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md` (worktree
`v042-money-back`, called "the draft" below) now exists: r1, **UNSIGNED**, with its own round 1 applied (draft
`:1-4`). It owns the new sentence, its inventory of every place that states the guarantee (its §3), the edits the
guard, rejoin, B2 and C1 notes must make (its §6), and how it lands: inside B2's one terms version in v0.4.2, if
Quinn signs before B2's terms text is final (its §5 item 3 and question 2). This plan relies on it only as a separate
change, with its own review and Quinn's signature. Its words are unsigned (U1 in §9).

**Who runs what.** Each agent runs at the model and effort the dispatch's model map of 2026-12-02 gives (PR #98, open
when round 1's fact-check read it). Where the map differs from an agent's checked-in definition (the `model:` and
`effort:` lines in `.claude/agents/<name>.md`; `CLAUDE.md:127-134`), the map governs, and the dispatch passes that
level by hand. Nothing delegated runs on Fable.
- `test-writer`, `console-ui` and `reviewer`: Opus 5.5 at high (`test-writer.md:9-10`, `console-ui.md:9-10`,
  `reviewer.md:11-12`).
- `implementer`: Opus 5.5 at high for T1 (`implementer.md:12-13`; decision D1).
- `contract-engineer`: Opus 5.5 at xhigh (`contract-engineer.md:11-12`), for T1a's sign-off and stop condition 3.
- `contract-reviewer`: Opus 5.5 at xhigh (`contract-reviewer.md:9-10`).
- `docs-keeper`: Sonnet 5.5 at high, the map's level, passed by hand because its definition says medium
  (`docs-keeper.md:15-16`).
- `integrator`: Opus 5.5 at high (`integrator.md:16-17`), used only if a merge conflicts.
- The main session: the reads, the two proofs, and every step that waits for Quinn's word.

## 0. The plan on one page

**What the student gets** (the note's §1, `:33-51`). A student whose membership ended opens Settings, then
Membership. Under the status row they find the two plans with the server's lines, a terms tick, and buttons that open
the payment page in their browser. Once the payment lands, the row reads Active and one slot runs. Nothing changes in
the cloud, the engine, the wizard, the upgrade sheet or `app/src/account.rs`.

**The order.**
1. **T0, read the day's state.** The main session reads; nothing is written.
2. **T1, the commands, and T2, the section,** run side by side, since they share no file. T1 starts with T1a,
   `contract-engineer`'s sign-off on its Credential Manager tests. Each starts with its tests, and those tests are seen
   failing first.
3. **The code reviews.** `reviewer` reads T1 and T2, and `contract-reviewer` reads both diffs (R10).
4. **T3, the documents.** `docs-keeper` writes them, then `reviewer` reads them.
5. **S, the staging proof.** The main session runs it on the Stripe sandbox. Quinn logs the Stripe CLI in, in test
   mode.
6. **Checkpoint.** Quinn reads S's report. Then the PR is called ready, and it merges once CI is green and both
   reviews pass.
7. **The gates before a tag.**
   - **Gate G** (Quinn's answer 2): the guard's G2 and G7 are in production.
   - **Gate M** (question 1 in §10, recommended): the new money-back sentence is in production's catalog before the
     tag, or goes out in the tag's own billing-function deploy, after the tag has published the site and the app
     (§4, "G and M").
8. **P, the production proof.** It goes as far as Stripe's page and is not paid. **Waits for Quinn's word**
   (question 2 in §10).
9. **The tag.** It is v0.4.2, with B2 and C1 (Quinn's answer 4), or the next tag if a gate is not met by then.
   **Waits for Quinn's word.**

**Waiting for Quinn's word:** steps 8 and 9. The production reads in T0.3, gates G and M, and P also wait for Quinn to
authorize the `supabase-prod` connector, read only (§4, "G and M"). Two more steps sit outside this plan but gate it:
the guard's production deploy (the guard's own plan), and every step of the money-back change (signed text, the terms
and a billing deploy).

**Quinn's checkpoints:** the review of this plan, and S's report before the PR is called ready (the note `:522-523`).

## 1. Quinn's answers, and what each one changes here

### Answer 1: no queue

Quinn, 2026-12-02 (the note `:596`): calling `account.rs`'s browser opener unchanged does not put this item behind B2
and C1.
- T1 and T2 start as soon as this plan is reviewed. They wait for neither B2 nor C1 to merge.
- The only tie to C1 is C1's D9 (`docs/specs/2026-12-01-v042-terms-reacceptance-design.md:307-336`, worktree
  `v042-c1-spec`, PR #105, not merged).
  - If this item merges first, C1's T1 retargets `app/tests/membership.rs` (its R7 pin and its consent replies), and
    C1's T5 rewords R7's sentence.
  - If C1 merges first, T1 here writes C1's sentence itself. T0 checks which happened.
- Stop condition 4 (§7) covers the one way this answer could stop holding: B2 or C1 changing the opener
  (`account.rs:646-669`) before this item merges.

### Answer 2: the guard first

Quinn, 2026-12-02 (the note `:605`): this item ships only after the guard's G2 and G7 are in production. The guard
deploys on its own, ahead of the tag, once its staging proof passes.
- This is **gate G**. The main session checks it immediately before the tag (§4, "G and M").
- **What it needs from the order of merges.** The guard can go to production on its own only from a `main` commit
  made before B2 merges. After B2 merges, every `main` commit carries B2's terms version, and checkout would record it
  before the page that states it is up (the guard note §7, "The order with B2",
  `docs/specs/2026-12-01-second-subscription-guard-design.md:603-613`; the B2 note's D12,
  `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:570-579`).
- **If B2 merges before the guard reaches production,** the guard goes out only in the tag's own billing-function
  deploy. That deploy runs after the tag has published the site and the app (the B2 note's D12, "the order",
  `:562-568`; a `v*` tag publishes the installer and `latest.json`, `HANDOFF.md:70-72`). An app carrying this section
  would then be out before the guard. In that case this item does not ride that tag. It takes the next one, as the
  default in Quinn's answer 4 already provides (stop condition 8).

### Answer 3: replaced by the money-back ruling

Quinn, 2026-12-02 (the note `:616`): "I don't think they should be able to get their money back once every 12 months.
Just the 30-day guarantee". Then, offered three choices: "First yearly charge only: the guarantee covers only the first
yearly charge an account ever makes. Renewals are not refundable."

**What it means for a returning account.** This is the draft's reading, its P12a (a) to (d) (draft `:66-80`), which
are unsigned. By those readings it depends on what the account paid before, not on the fact that it is returning.
- **An account that has made a yearly charge before** gets no money-back on the yearly charge it makes when it
  returns. This includes an account that kept a yearly plan (P12a (c)), and one that took the money-back (P12a (b)).
  The note's R4 row "The money-back refund taken" (`:146`) is this case.
- **An account that has never made a yearly charge,** because it paid every 4 weeks (P12a (d)) or ended inside its
  trial, which charges nothing (P12a (a)), makes its first yearly charge when it returns on Yearly. The guarantee covers
  that charge. The note's own staging proof uses this kind of account (§5 steps 1 and 4, `:460-473`: a 4-week trial
  is ended, then the student picks Yearly).

So the summary in this plan's dispatch, that a returning account's yearly charge "is not a first yearly charge", holds
only for the first kind. The offer reads no account (`cloud/supabase/functions/billing-checkout/handler.ts:270`), so
every account sees the same sentence, and it must be true for both kinds. The draft's catalog line, "30-day money-back
guarantee on your account's first yearly charge" (draft `:47`), states the rule and claims no particular charge, so
it is true for both (draft `:62-64`). That closes the point; the words are still Quinn's to sign.

**What has not changed yet.**
- The published terms cover "a yearly charge, the first one or any renewal", with one money-back refund in any 12
  months (`site/terms.html:97`).
- The plans sentence reads "30-day money-back guarantee on each yearly charge" (`cloud/supabase/functions/_shared/price_catalog.ts:113`).
- The same rule is signed text: the cloud design's P12 (`docs/specs/2026-09-09-knowlu-cloud-design.md:1095-1098`)
  and `VISION.md:154-155` ("on each yearly charge").

None of these has been edited.

**Who owns the dependency.** The new sentence, and the terms that state it, belong to the money-back amendment and to
its own change. The draft's §3 is the one inventory of every place that states or pins the guarantee, and its §6 says
what the guard, rejoin, B2 and C1 notes must change. This plan edits none of those places and keeps no list of its
own, so there is one inventory. The draft's §6 rejoin row asks the note's planner, after Quinn signs, to change the
note's §1 illustration and R4's row and to withdraw question 3. Those are not tasks in this plan.

**What this plan does.**
- **D2. No app change follows the sentence.** The section shows the server's lines as text (R2). So the new sentence
  reaches it when the billing functions deploy, with no app release. One pin keeps it that way: no string in
  `rejoin.js` names a guarantee, a refund or money (T2's `the_row_holds_no_price`).
  - *Reason:* the sentence will change after this code is written, and the app must follow it without a release.
- **D3. Nothing here honours a refund by hand.** The note's recommended standing exception is not taken (`:616`).
  Which terms govern a refund for a student who came back this way is the money-back amendment's question 4 and its
  README check (draft §3, "The cloud README", item 4), not this plan's.
  - *Reason:* Quinn ruled the exception out.
- **The order** between this section and the new sentence is question 1 in §10.

**The note's lines that assumed the old answer 3 or the old sentence.** The note itself is not edited beyond Quinn's
answer lines.

| The note | What it says | What this plan does instead |
|---|---|---|
| `:41` (§1) | the yearly line ends "30-day money-back guarantee on each yearly charge." | It is the server's line at `d550ea45`, shown "for illustration" (`:45-46`). Nothing is built from it. T2's pins name none of the server's words, and S records whatever staging serves (§6, S3). |
| `:146` (R4, "The money-back refund taken") | "A second money-back within 12 months is question 3." | Under P12 as amended, which governs every account from the tag whatever terms it accepted (Quinn's answer to the draft's question 4, 2026-12-02: "New rule for everyone at once"), that account's next yearly charge is not its first, so it has no money-back at all. The row's "Yes, no trial" stands: the plans still show. What the yearly line says is the amendment's sentence. No code reads this row's refund history. |
| `:606-615` (§8, question 3) | a standing exception, honoured by hand | Not taken (`:616`; D3). |
| `:83-84` (R2's reason) | P9 asks for "on yearly, the money-back" before the card | This still holds: P9 asks for P12's terms (the cloud design `:1083-1087`), and the amendment changes P12. The section shows them by showing the server's line. |
| `:49`, `:125`, `:479` (the confirmation mail) | "Your Knowlu subscription has started" | For a yearly plan the same mail also carries the catalog's money-back sentence (`stripe-webhook/handler.ts:204`). S records that line too (§6, S5). |
| `:658` (§9, M7) | the history of the old question 3 | Left as history. |

### Answer 4: "Just do the three"

Quinn, 2026-12-02 (the note `:634`): "It really doesn't matter. Just do the three." The controller's reading, which
is a reading and not Quinn's words: the v0.4.2 tag carries B2, C1 and this item, and the note's fallback stays the
default if this item is not ready when B2 is.
- **"Ready" in this plan means:** T1 to T3 have merged; S has passed and Quinn has read its report; gate G is met;
  and gate M is met if Quinn takes question 1.
- If C1 rides the tag, the tag waits at least 14 days after C1's terms email (the C1 note's D6), and this item waits
  with it (the note `:617-634`).
- With three Contract pieces in one tag, each keeps its own `contract-reviewer` reads and its own proof. This item's
  are T1, T2, S and P.

## 2. What moved since the note was read, and what was confirmed

**The note's cites that moved.** Every builder works from the "Here" column. Cites not listed were re-read and still
match: `account.rs` throughout, `scheduler.rs:57, 291-299, 564-566, 573-578, 704-708, 775-786, 891-903, 1160, 1171`,
`mail/live.rs:117-122`, `main.rs:181, 270`, `settings.js:31, 126, 137`, `account.js` throughout, `wizard.js:25, 33,
223-224`, `reconsent.js:11`, `status.js:26`, `ui_settings.rs:47, 53-76, 107`, `stripe-webhook/handler.ts:207-208,
214-230, 246`, `billing-checkout/handler.ts:41, 270`, `cloud/supabase/README.md:194-195, 198-205`, and the roadmap's
`:651-652, 1195, 1202-1207`. Three cites did not move but are given here one line earlier, because the range now starts
at the `#[test]` line: `ui_settings.rs:99-110` as `:98-110` (`membership_says_only_what_the_status_carries`, `fn` at
`:99`), `ui_plans.rs:76-138` as `:75-138` (the sheet's two pins, `fn` at `:76`), and `ui_plans.rs:143-150` as
`:142-150` (`no_static_script_or_page_writes_a_dollar_amount`, which scans every shipped script; `fn` at `:143`).
`ui_plans.rs` is unchanged since `d550ea45`.

| The note's cite | Here | What is there |
|---|---|---|
| `HANDOFF.md:107-111` | `HANDOFF.md:142-149` | "First in v0.4.2", item (b) at `:145-146` |
| `app/src/lib.rs:4-24` | `:4-25` | the module list; `open_folder` (F-24, #101) is now `:15` |
| `settings.js:174-175` | `:176-177` | the status carries no cancel flag |
| `settings.js:176-188` | `:178-190` | `drawMember` |
| `settings.js:179` | `:181` | no Manage subscription for `none` |
| `settings.js:511-512` | `:521-522` | Settings opens a policy only from inside `#set-policy` |
| `settings.js:533-539` | `:528-533`, `:543-549`, `:606` | `API`, `redraw()`, `window.KnowluSettings` |
| `settings.js:565` | `:575` | the frame's own `account_status` read |
| `settings.js:584-593` | `:594-603` | `unmount` |
| (not cited) | `settings.js:24`, `:63-71`, `:174` | `SLOTS`; `accountHtml()`, whose Membership list closes at `:70`; `notify("account", a)` |
| `kit.js:8-16, 48-51` | `:8-16`, `:53-57` | `owed()` and `owedHtml()` |
| `ui_settings.rs:148` | `:161` | "Manage subscription" word for word |
| `billing-checkout/handler.ts:304` | `:309` | a tester is refused |
| `billing-checkout/handler.ts:306-313` | `:311-318` | D5's row check and the trial |
| `billing-checkout/handler.ts:341-345` | `:346-350` | T1b expires the open pages |
| `billing-checkout/handler.ts:347-355` | `:352-360` | the `auto_renew` consent row |
| `billing-checkout/handler.ts:357-367` | `:362-372` | the Stripe page is made |
| `billing-checkout/handler_test.ts:278-297, 287-296` | `:304-323`, by name `the_trial_is_fourteen_days_on_a_first_subscription_only` | no second trial; `canceled` and `none` with an old id at `:313-322` |
| `billing-checkout/handler_test.ts:299-318` | `:325-344`, `an_account_with_a_live_subscription_is_refused` | a live subscription is refused |
| `billing-checkout/handler_test.ts:662` | `:688`, "an expired (P8) or ended (P9) grant…" | an ended grant reaches checkout |
| `docs/reference/app.md:7-10` | the same lines | the count is now 73 / 30 / 92 after F-24 |

**Settled since the note.** Open folder (F-24) has merged (#101). It is its own module (`app/src/open_folder.rs`,
`lib.rs:15`), with its own pin (`app/tests/handler_lists.rs:129-140`). The note's line "whichever merges second
rebases and recounts" (`:540-541`) now means only that this item rebases on it.

**Confirmed for T1.**
- `account.rs`'s `now_unix` is private (`:591`), so `membership.rs` reads the clock as `jiff::Timestamp::now().as_second()`,
  as `telemetry.rs:334` does.
- `NO_SESSION` is also private (`:1368`). Its sentence, "no session", reaches `membership_checkout` through
  `refresh_privacy` (`:1548-1553`, by way of `privacy_token`, `:1508-1511`).
- `membership_refresh`'s token read goes through `load_session` instead (`:128-132`). With nothing stored, it answers
  wincred's own sentence as it came (`:129`): "no credential '<target>' in Credential Manager (error <code>)"
  (`engine/src/wincred.rs:119-120`), which holds the profile's credential target name. So its test pins `session_ok`,
  not that sentence (U3 in §9, settled).
- `SchedulerMode` is `knowlu_engine::schedule::SchedulerMode` (`engine/src/schedule.rs:8-9`), which is `Copy` and
  `PartialEq`, so the R9 decision can be a pure function over it.
- `run_slot` takes an `AppHandle` (`scheduler.rs:719-723`), so `membership_refresh`'s wrapper takes one.
- The eight helpers T1's tests use live inside `app/tests/account.rs`, not in a support file, so
  `app/tests/membership.rs` carries its own copies:
  - `loopback` (`:12`), `Cleanup`, the `Drop` guard that deletes each named target (`:180-189`), `ApiBase`
    (`:720-745`), `closed_loopback_base` (`:751-757`), `consent_reply` (`:1572-1574`), `console_vault` and
    `point_console_vault_at` (`:2475-2498`; `console_vault` returns a `Cleanup`, `:2476`, `:2484`), and
    `assert_the_profiles_request` (`:2502-2507`; used at `:2537`, `:2566-2567`, `:2602`), which
    `the_commands_use_the_vaults_session_never_the_pending_one` needs to check the bearer and the anon key;
  - only the cross-process lock is shared, included by `#[path]` (`:200-204`).

## 3. Checked against VISION and the two rules

- **Ambient first, and nudges only for a real risk** (`VISION.md:181-182`). The section lives in Settings only, with
  no sheet and no line on Home (R1).
- **Failures are visible** (`VISION.md:183`). Every failure draws its own sentence (R5, R7). A lost session says why
  and shows no buttons.
- **No single-user assumptions** (`VISION.md:189`; `CLAUDE.md`'s first rule).
  - Each profile's commands read their own `config/cloud.yaml` and their own session (R6).
  - None of them reads the pending target, which can hold a second student's session while that student is onboarding
    on the same machine (`account.rs:2225-2228`).
  - The tests use generated targets and `example.invalid` addresses. Nothing names a person, a school, an account or a
    machine.
- **Never regenerate a frozen reference** (`CLAUDE.md`'s second rule). No engine file and no fixture is among any
  task's files.
- **The price** (`VISION.md:153-157`). The section shows what the server sells and holds no figure. VISION's
  money-back words are signed text, and changing them is the amendment's job (§1, answer 3). This plan does not edit
  VISION.
- **Credentials stay in the keychain** (`VISION.md:185-187`). The session stays in Credential Manager. No app line
  logs a token, a Stripe id, a request path or an address (S step 7).

## 4. The tasks, in order

The lane branch is `feat/v042-rejoin`, cut from `origin/main`. T1 and T2 each get a worktree of their own and merge
into the lane branch. They share no file (the note `:493-494`).

### T0. Read the day's state (main session; writes nothing)

Run before T1 and T2 are dispatched, and again before the PR. Items 3 and 6 run once more before P.
1. **Has C1 (#105) merged?** This decides R7's sentence in T1, and whether C1's D8 has already retargeted this
   item's consent replies.
2. **Has B2 or C1 changed `open_in_browser`** (`account.rs:646-669`)? If so, stop condition 4 applies.
3. **The guard:** has it merged, has its staging proof passed, is it in production, and has B2 merged? This decides
   whether gate G can be met in v0.4.2's tag (§1, answer 2). If the guard is not yet in production and B2 has not
   merged, the main session holds B2's merge until the guard is in production, or, if the guard is not ready, tells
   Quinn before B2 merges that merging it takes this item out of v0.4.2 (stop condition 8). That applies answer 4's
   default; it is not a new question. Whether the guard is in production is a production read: it waits for Quinn to
   authorize the `supabase-prod` connector (§4, "G and M").
   - **The hold is recorded where B2's merge is decided.** At T0.3's first read, the main session records the hold in
     B2's PR description and as one line under `HANDOFF.md`'s v0.4.2 heading. The hold stays recorded until gate G's
     guard deploy is read in production, or until Quinn has been told.
4. **The money-back change:** is the amendment signed, does it ride B2's terms version (the draft's question 2), and
   is it on staging? This decides gate M and what S will see.
5. **Recount** `main.rs`'s two lists by script, the way `docs/reference/app.md:7-10` counts them.
6. **Before P: the build's policy versions against the live site.** Compare the `TOS_VERSION` and `PRIVACY_VERSION`
   the build would carry (`account.rs:24-25`) with the dates the live knowlu.com terms and privacy pages publish. P's
   wizard sign-up records both versions, and so does `checkout_url_at`'s consent retry (`:1345`); the account function
   accepts any date up to tomorrow (`cloud/supabase/functions/account/handler.ts:283-285`). They differ whenever the
   build contains B2's merge and the tag has not yet published B2's pages (the B2 note's D12, `:575-577`). If they
   differ, P runs on a build of the last commit before B2's merge that contains this item, which exists only if this
   item merged first. If no such commit exists, P waits until after the tag's site deploy, and then it proves the
   released build instead of gating the tag (stop condition 12).

*Why the main session:* it holds the PR and deploy state, and no subagent holds a session.

### T1. The commands

- **Builds:** after T1a, `test-writer` (Opus 5.5, high) writes the tests and runs them red. Then `implementer` (Opus
  5.5, high; D1) writes the code.
- **Reviews:** `reviewer` (Opus 5.5, high) and `contract-reviewer` (Opus 5.5, xhigh), each on T1's diff (R10).
- **T1a. The sign-off, before any test is written.** `test-writer`'s own rule: "A test that touches the real
  Credential Manager needs contract-engineer's sign-off first (stop and hand back, naming the test)"
  (`.claude/agents/test-writer.md:21`). `contract-engineer` (Opus 5.5, xhigh) signs off, by name:
  - the seven tests that store or read a session the way `console_vault` does (`app/tests/account.rs:2487`):
    `the_commands_use_the_vaults_session_never_the_pending_one`, the three `checkout_*` tests,
    `a_refusal_is_the_servers_sentence`, and the two `refresh_*` tests;
  - the copied helpers the credential tests run on (§2): `console_vault` and `Cleanup` (they write and delete the
    credential), `ApiBase` (it sets the process-wide `KNOWLU_API_BASE` under `CREDMAN_LOCK`, `:720-745`) and
    `closed_loopback_base` (`:751-757`).
  Or it writes those seven tests itself, and `test-writer` writes the other three and the handler test. The sign-off
  lands in `docs/reports/`.
  - *Why `contract-engineer`:* the agent definition asks for it. `app/tests/membership.rs` is not one of the contract
    list's tests (U2, answered at round 1), so this sign-off, and not stop condition 3, is how `contract-engineer`
    comes into T1.
- **D1. `implementer` runs at high, not the note's medium** (the note `:504`).
  - *Reason:* high is what `implementer`'s definition gives (`.claude/agents/implementer.md:13`; `CLAUDE.md:130`).
    The first of `CLAUDE.md`'s questions for choosing a level ("No agent fits? Ask in order", `:140-141`) is "could a
    silent error corrupt vault bytes, leak a credential or student data, move money or break a release (Opus; `xhigh`
    on the contract list, `high` elsewhere)?". A slip here could open a checkout on another student's account (R6)
    or record a consent nobody gave (R7), and `membership.rs` is off the contract list.
  - *Recommendation:* high.

**Files.**

| File | Change |
|---|---|
| `app/src/membership.rs` (new) | the three commands and their inner functions |
| `app/src/lib.rs` | one line, `pub mod membership;`, between `mail_steps` (`:13`) and `onboarding` (`:14`) |
| `app/src/main.rs` | three names in the console's list (`:270`); none in the wizard's (`:181`) |
| `app/tests/membership.rs` (new) | the note's §4 Rust tests |
| `app/tests/handler_lists.rs` | one test |
| `app/tests/support/credman_lock.rs` | its header's list of including files (`:2`) gains `membership` |
| **Contract list, not edited:** `app/src/account.rs` | Called unchanged: `cloud_config` (`:855`), `auth_base` (`:71`), `valid_access_token_at` (`:516`), `fetch_entitlement_at` (`:976`), `save_cache` (`:924`), `refresh_privacy` (`:1548`), `checkout_offer_at` (`:1302`), `checkout_offer_answer` (`:1321`), `checkout_url_at` (`:1340`), `open_in_browser` (`:646`), `UNREACHABLE` (`:175`), `EntitlementState` (`:954`). |
| **Contract list, not edited:** `app/src/credentials.rs`, `engine/src/wincred.rs`, `engine/src/ledger.rs` | Reached only through `account.rs` (`:129`, `:929`, `:1509`). |
| **Not edited:** `app/tests/account.rs` | Its helpers are copied (§2). The contract list's "entitlement tests" (`CLAUDE.md:138`) gives no path; see U2 and stop condition 3. |

**The exact change.** This follows the note's R5, R6, R7 and R9. No code is written out here.
1. **`membership_refresh_in(vault, data_dir)`.** It runs `refresh_entitlement`'s steps in order (`account.rs:994-1001`):
   `cloud_config`, `auth_base`, `valid_access_token_at` on the vault's `session_credential_target`,
   `fetch_entitlement_at`, then `save_cache`. Running them one by one lets the answer say which step failed. It
   answers `{ok, error, status, plan, current_period_end, session_ok}`:
   - **Every step works:** `ok: true`, the three fresh fields, and `session_ok: true`.
   - **A step fails:** `ok: false`, that step's sentence as it came, and the three fields `null`. The page then uses
     the frame's cached read (R5). `session_ok` depends on the step:
     - `false` when `cloud_config` or `auth_base` fails;
     - for the token, `true` only when its sentence starts with `UNREACHABLE` (`:175`), the clause a refresh carries
       when the network fails (`:202`, by way of `:477-487`);
     - `true` when `fetch_entitlement_at` or `save_cache` fails, because the token was read.
   - `entitlement.json` is written only by a `save_cache` that succeeds. Any failure leaves it as it was (`:992-993`).
2. **`membership_offer_in(vault)`.** The same token read, then `checkout_offer_at` (`:1302-1316`), answered through
   `checkout_offer_answer` (`:1321-1329`) as `{ok, error, terms_version, plans, note}`.
3. **`membership_checkout_in(vault, data_dir, plan, amount_cents, terms_version, open)`.**
   - First a fresh `refresh_privacy` (`:1548-1553`). Only `Accepted` goes on.
     - `Older` answers R7's sentence and stops: "Accept the privacy update first, then choose a plan.", or C1's
       "Accept the terms or privacy update first, then choose a plan." if C1 merged first (T0).
     - A fresh read never answers `Unknown` (`:1526, 1551-1552`). If it ever did, it is not `Accepted`, so it stops
       with the same sentence (this plan's reading of R7's "nothing … unless").
     - An error answers as it came, and nothing is sent.
   - Then the token read and `checkout_url_at` (`:1340-1350`), unchanged, then `open(url)`. The wrapper passes
     `account::open_in_browser` (`:646`); a test passes a recorder.
   - It answers `{ok, error}`. The URL never reaches the answer, as with `open_checkout` (`:1686`).
4. **The three Tauri wrappers.** Each is `#[tauri::command(async)]` over `ConsoleState`'s `vault` and `data_dir`, as
   `privacy_status` is (`:1602-1605`). `membership_checkout` takes `(plan: String, amount_cents: i64, terms_version:
   String)`, and the page sends `{ plan, amountCents, termsVersion }`, as `open_checkout` does (`:1673-1677`). This
   is the one fixed point between T1 and T2.
5. **R9, in `membership_refresh`'s wrapper.**
   - It reads `scheduler::entitlement_state` before and after the inner refresh (`scheduler.rs:291-299`).
   - It calls a pure `slot_after_refresh(before, after, mode, device_ok, paused)`. That function answers true only for
     `NotEntitled` to `Entitled`, `mode == SchedulerMode::App` (`:564-566`), `device_ok` (`:573-578`) and not
     `paused` (`:57`).
   - When it answers true, the wrapper spawns `scheduler::run_slot(&app, false)` (`:719-723`) on its own thread, as
     the mail backfill does (`mail/live.rs:117-122`).
6. **The clock** is `jiff::Timestamp::now().as_second()` (§2).
7. **Registration:** the three wrappers go in the console's list only (`main.rs:270`).

The module never names `PENDING_TARGET` (`account.rs:32`), `checkout_offer`, `open_checkout` or `entitlement_now`, and
it calls no vault write (R6; the note's §3).

**The tests, written first** (the note `:366-411`).

*The rules for the file* (`app/tests/membership.rs`):
- Servers only on `127.0.0.1:0`.
- `CREDMAN_LOCK` is held by every test that writes a credential or sets `KNOWLU_API_BASE`, through an `ApiBase`
  guard (`app/tests/account.rs:720-745`).
- Each test uses a generated target with a `Drop` guard (`Cleanup`, `:180-189`), shaped like `console_vault`
  (`:2475-2498`).
- Nothing writes `PENDING_TARGET` (`:2466-2468`).
- Every consent reply carries both `privacy_version` and `tos_version`, the latter at `TOS_VERSION`, as
  `consent_reply` does (`:1572-1574`).

*The tests, by the note's names:*
- `the_commands_use_the_vaults_session_never_the_pending_one`
- `checkout_sends_nothing_unless_the_privacy_read_is_accepted`, with R7's sentence chosen at T0
- `checkout_reports_a_failed_privacy_read_as_itself`, cases (a) and (b)
- `checkout_sends_the_offer_shown_and_opens_one_page`
- `a_refusal_is_the_servers_sentence`, for checkout and for the offer
- `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was`
- `refresh_says_whether_the_session_works`. It pins `session_ok` and never wincred's sentence (§2).
- `a_slot_starts_only_on_the_turn_to_entitled_under_the_ticks_guard`. It covers every combination of the four
  `EntitlementState`s before and after, both modes, `device_ok` and `paused`.
- `membership_refresh_wires_the_slot`, a source pin
- `the_module_never_names_the_pending_session`, a source pin
- In `app/tests/handler_lists.rs`: `the_three_membership_commands_are_in_the_console_list_only`, on the pattern of
  `:129-140`.

**Seen red.** `app/tests/membership.rs` does not compile while the module is missing, and the handler test fails its
assertion. `test-writer` records both before the code is written.

### T2. The section

- **Builds:** `test-writer` (Opus 5.5, high) writes the pins and runs them red. Then `console-ui` (Opus 5.5, high),
  whose area is `app/static`, writes the code.
- **Reviews:** `reviewer` (Opus 5.5, high) and `contract-reviewer` (Opus 5.5, xhigh), each on T2's diff. T2 draws the
  price lines and the terms tick (R10).

**Files.**

| File | Change |
|---|---|
| `app/static/js/carried/rejoin.js` (new) | the section |
| `app/static/js/pages/settings.js` | `SLOTS` (`:24`); the host after Membership's list (`:70`); one new `API` call (`:528-533`); the header comment (`:5-10`, `:21`) |
| `app/static/index.html` | one script tag after `pages/settings.js` (`:45`) |
| `app/tests/ui_rejoin.rs` (new) | the note's §4 pins |
| `app/tests/ui_settings.rs` | the `SLOTS` pin (`:47`); one pin for the new call; the reworded comment (`:53-54`) |
| **Contract list** | none touched |
| **Named unchanged** | `carried/account.js`, `wizard.js`, `kit.js`, `reconsent.js`, `app/tests/ui_plans.rs`, `app/tests/ui_wizard.rs` |

**The exact change.**
1. **`settings.js`.**
   - `SLOTS` (`:24`) becomes `["rejoin", "sources", "week", "status", "updates", "report"]`. That is page order,
     because Membership comes before Sources (`:57`).
   - In `accountHtml()`, directly after Membership's `</ul>` (`:70`) and still inside `data-section="membership"`, add
     `<ul class="st-rows st-slot" data-slot="rejoin"></ul>`. This copies the `updates` and `report` hosts (`:126, 137`).
   - `API` (`:528-533`) gains `rereadAccount()`. It asks `account_status` again and draws the answer through
     `drawAccount` (`:160-175`), so the status row shows the fresh words and every section's `account(a)` runs
     (`:174`). A late answer after leaving Settings draws nothing (`live(seq)`, `:52`).
   - The header gains `rejoin` in its slot list (`:5-10`). Its last sentence (`:21`) is reworded: the frame's own
     words show no price, plan price or trial length (A2), and the rejoin section draws the server's offer (the note's
     R2).
   - Nothing else changes: `STATUS_WORDS`, `PLAN_WORDS`, `drawMember` and the portal button stay as they are.
2. **`rejoin.js`** registers `KnowluRouter.addSection("rejoin", …)` and does what the note decides.
   - **Who sees plans** (R4, R5). A pure deciding function draws plans only when all of these hold:
     - the latest status is `canceled` or `none`;
     - the profile has an account and is not a tester;
     - `session_ok` is true.
     Every other status draws nothing.
   - **Once per visit** (R5). When the frame's read answers `canceled`, `none` or no status for an attached
     non-tester, the section asks `membership_refresh` once, then `api.rereadAccount()`, then `membership_offer`.
     The `account(a)` call that the re-read itself triggers must not start a second refresh.
   - **What it draws** (R2, R2a, R7):
     - the wizard's lede, word for word (`wizard.js:33`);
     - the box "I accept the terms" and "Read the terms.", where "terms" is a `data-policy="terms"` button handled by
       this file's own click handler, which calls `open_policy` (`account.js:235-240`);
     - Yearly (`btn`) then Every 4 weeks (`obtn`), each a `data-start` control drawn through `KnowluKit.owed()` and
       `owedHtml()` (`kit.js:53-57`);
     - the offer's lines and note, set as text.
     The buttons stay disabled until an offer is held and the box is ticked. With no offer, it shows the sheet's
     sentences and Try again (`account.js:25-26, 153-168`).
   - **A lost session** (`session_ok` false): its sentence, and no buttons.
   - **A press** (R8):
     - one at a time, and both buttons are disabled at once;
     - it asks `membership_refresh` first, and an entitled answer means `rereadAccount()` and nothing more is drawn;
     - otherwise it calls `membership_checkout` with `{ plan, amountCents, termsVersion }` from the held offer;
     - a refusal shows the server's sentence and asks for the offer again (`account.js:207-208`).
   - **The wait** (R8).
     - The time the page opened is kept in a module-level variable that mount does not reset.
     - For two minutes: the waiting line (`wizard.js:224`), both buttons disabled, and `membership_refresh` asked
       every 3 seconds while Settings shows.
     - Unmount stops the asking but not the wait.
     - An entitled answer means `rereadAccount()` and "Your subscription is active." (`wizard.js:223`).
     - After two minutes: "Still not subscribed. When the payment page is done, choose a plan again."
       (`account.js:219`), and the buttons return.
   - **`redraw()`** redraws the section when the owed flag changes (`reconsent.js:11`; `settings.js:543-549`).
   - **Nothing is stored,** the tick starts unticked on every visit, and the file holds no figure.
   - **The only calls** it makes are `membership_refresh`, `membership_offer`, `membership_checkout`, `open_policy`
     and the frame's `rereadAccount`.
3. **`index.html`.** `<script src="js/carried/rejoin.js" defer></script>` goes among the carried scripts (`:46-56`),
   after `pages/settings.js` (`:45`).

**The pins, written first** (the note `:413-444`), by the note's names, in `app/tests/ui_rejoin.rs`:
- `the_section_sits_in_membership`
- `plans_only_for_an_ended_or_absent_membership`
- `a_lost_session_draws_its_sentence_and_no_buttons`
- `the_row_asks_first_then_offers`
- `the_offer_is_text_yearly_first`. It also checks that the two keys it sends are `SELLING`'s, read as
  `ui_plans.rs:200-210` reads them for the wizard and the sheet. That test reads only those two files today.
- `the_row_holds_no_price`. It also checks that no string literal names "money", "guarantee" or "refund" (D2).
- `the_buttons_wait_for_the_terms_tick`
- `the_terms_link_opens_through_this_files_own_handler`
- `a_press_is_one_at_a_time_reads_first_and_sends_the_offer_shown`. It also pins the call's shape,
  `KnowluData.call("membership_checkout", { plan: plan, amountCents: …, termsVersion: … })`, which T1's wrapper takes.
- `the_buttons_stay_off_for_the_whole_wait`
- `the_wait_survives_leaving_settings`
- `a_refusal_says_the_servers_sentence_and_asks_again`
- `the_plan_buttons_are_start_controls`
- `the_row_says_how_to_cancel`
- `only_the_membership_commands_are_called`

In `app/tests/ui_settings.rs`:
- the `SLOTS` pin (`:47`) gains `"rejoin"` first;
- a new pin, `a_section_can_ask_the_frame_to_read_the_account_again`, says `API` holds `rereadAccount`, which calls
  `account_status` and `drawAccount` under `live(seq)`;
- the comment on `membership_shows_no_price` (`:53-54`) is reworded as the note says (`:443-444`).

**Seen red.** While `rejoin.js` is missing, `ui_rejoin.rs`'s reads fail, and so do the `SLOTS` pin and the new pin.
`test-writer` records this before the code is written.

### T3. The documents

- **Builds:** `docs-keeper` (Sonnet 5.5, high), dispatched with the effort passed by hand, because its definition says
  medium (`docs-keeper.md:16`). **Reviews:** `reviewer` (Opus 5.5, high). No contract-list file.
- **`docs/reference/app.md`.**
  - Recount the console command count (`:7-10`, today 73 / 30 / 92) by the same script. Never add three to the old
    figure, because other v0.4.2 lanes edit the same lists.
  - Add one paragraph on the three commands: what each answers, that each reads the vault's own session and never
    the pending one, and that together they write only `entitlement.json` and `privacy.json`.
- **`HANDOFF.md`, after the merge.** Mark item (b) done (`:145-146`) and finding 4 closed (`:138`). Edit by heading, on
  that day's `main`, because all five v0.4.2 lanes edit this file (the note `:525-532`).
- In both files, whichever lane merges second rebases and recounts (the note `:528-532`).

### CR. The code reviews (each report lands in `docs/reports/`)

1. **CR1, T1's diff:** `reviewer`, then `contract-reviewer`.
2. **CR2, T2's diff:** `reviewer`, then `contract-reviewer`.
3. **CR3, T3's diff:** `reviewer`.
4. **CR4, the lane branch against `origin/main`:** `reviewer` reads the file list. No `account.rs`, nothing under
   `cloud/`, no engine file, no fixture, and no wizard or sheet file (the note's ledger, `:564-569`). The diff must
   hold only the files T1 to T3 name. The gate is `cargo build --workspace` and `cargo test --workspace` from the root,
   with 0 warnings apart from the accepted `.rsrc` line.

A finding that needs a contract-list edit is stop condition 2, not a fix.

### S. The staging proof (main session; §6)

It runs after CR, on a dev build of the lane branch. It needs Quinn to log the Stripe CLI in, in test mode, and
nothing else from Quinn. It moves no real money, because the Stripe sandbox only.

### C. Checkpoint, then the merge

1. Quinn reads S's report (the note `:522-523`).
2. The PR says what was run and what was seen (`CLAUDE.md`, "Gates and conventions"). It merges once CI is green and
   `reviewer` and `contract-reviewer` have passed.
3. Merging changes nothing a student sees until a tag. Merging does not wait for gates G and M.

### G and M. The gates before a tag (main session reads; nothing is written)

- **The reads need Quinn.** Production is read "read-only, on Quinn's word" (`HANDOFF.md:173`), through the
  `supabase-prod` connector once Quinn authorizes it in the browser. The gate reads below, T0.3's and P's wait for
  that, a read only. Ask for it when the tag is in sight, not at the gate.
- **Gate G** (answer 2). Read production:
  - the deployed `billing-checkout` carries G2;
  - the deployed `stripe-webhook` carries G7;
  - the guard's own production proof has passed (the guard's question 4).
  If B2 merged before the guard reached production, the gate cannot be met in this tag (§1, answer 2).
- **Gate M** (question 1 in §10, if Quinn takes it). The amendment's sentence is either already in production's
  catalog, or goes to production in this tag's own billing-function deploy, page first (the B2 note's D12,
  `:562-568`). It is met exactly when the amendment rides B2's terms version and B2 rides this tag (the draft's §5
  items 3 and 4).
  - *The window it allows.* In the second case the tag publishes the site and the app before the billing functions
    deploy (`release.yml:292-298`; the B2 note's D12), so for that while an updated app shows today's sentence beside
    terms that now say first charge only. Gate M accepts that window, and gate G does not. The wizard and the sheet
    show the same line through the same window under B2's order, so this item adds no new exposure. G's window would
    open a second-subscription path that only this item adds.
- A gate not met takes this item out of the tag (stop conditions 8 to 10). The tag does not wait for it.

### P. The production proof (main session; §6). **Waits for Quinn's word.**

It runs after gate G and before the tag, on a dev build of the merge commit pointed at production, or of the commit
T0.6 picks. It moves no money (question 2 in §10). Before it, the main session runs T0.3 and T0.6 again.

### V. The tag. **Waits for Quinn's word.**

- The tag is v0.4.2 with B2 and C1 (answer 4), or the next tag if this item is not ready (§1, answer 4).
- Releases are CI-only, from `release.yml` on a `v*` tag (`CLAUDE.md`, "Command and app contracts").
- After the tag, the main session reads `knowlu.com/releases/latest.json` and the release's assets. The PR's record
  says which tag carried this section.

## 5. Fidelity ledger

One row per step. "Ties to" names the note's decision (R1 to R11, §3, §4, §5) or one of Quinn's answers (A1 to A4,
§1). The note's own ledger (`:546-573`) ties each decision to its tests; this one ties each step to its source.

| Step | What it does | Ties to | Proved by |
|---|---|---|---|
| T0.1 | reads whether C1 merged | R7 (which sentence); A1 (C1's D9) | the sentence `checkout_sends_nothing_unless_the_privacy_read_is_accepted` pins |
| T0.2 | reads whether the opener changed | A1; the note's U4 | stop condition 4 |
| T0.3 | reads the guard's state and whether B2 merged; holds B2's merge or tells Quinn first; records the hold in B2's PR description and under `HANDOFF.md`'s v0.4.2 heading | A2, A4; R11 | gate G; stop condition 8 |
| T0.4 | reads the money-back change's state | A3; question 1 | gate M; S steps 3 and 5 |
| T0.5 | recounts the handler lists | R6 (console list only) | T3's count |
| T0.6 | before P, compares the build's policy versions with the live site's | the B2 note's D12 (`:575-577`); P | stop condition 12; P's report names the commit built |
| T1a | `contract-engineer` signs off the seven Credential Manager tests and the copied helpers, or writes those tests | `test-writer.md:21`; the note's §4 preamble | the sign-off in `docs/reports/` |
| T1, tests | the ten `membership.rs` tests and the handler test, red first | the note's §4 | their own red, then green |
| T1.1 | `membership_refresh_in`: the five steps (`account.rs:995-999`; the note's `:186` says four), `session_ok` by step, cache written only on success | R5, R6, R9 | `refresh_says_whether_the_session_works`, `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was` |
| T1.2 | `membership_offer_in` | R5, R6 | `a_refusal_is_the_servers_sentence`, `the_commands_use_the_vaults_session_never_the_pending_one` |
| T1.3 | `membership_checkout_in`: a fresh privacy read first, then checkout, then one page | R6, R7, R8 | `checkout_sends_nothing_unless_the_privacy_read_is_accepted`, `checkout_reports_a_failed_privacy_read_as_itself`, `checkout_sends_the_offer_shown_and_opens_one_page` |
| T1.4 | three async wrappers; `{ plan, amountCents, termsVersion }` | R6 | `the_three_membership_commands_are_in_the_console_list_only`; T2's call-shape pin |
| T1.5 | `slot_after_refresh` and the spawn | R9 | `a_slot_starts_only_on_the_turn_to_entitled_under_the_ticks_guard`, `membership_refresh_wires_the_slot` |
| T1.6 | the clock read outside `account.rs` | R6 (`account.rs` not edited) | CR4's file list |
| T1.7 | `lib.rs` line; console list only | R6 | the handler test |
| T1.8 | `credman_lock.rs` header names the new file | the note's §4 preamble and T1's files | `reviewer` |
| D1 | `implementer` at high | `implementer.md:13`; `CLAUDE.md:140-141`; R10 | none (agent level) |
| T2, tests | the fifteen `ui_rejoin.rs` pins and the `ui_settings.rs` changes, red first | the note's §4; D2 (A3) | their own red, then green |
| T2.1a | `SLOTS` and the host inside Membership | R1 | `the_section_sits_in_membership`; S step 3 |
| T2.1b | `rereadAccount()` | R5, R8 | `a_section_can_ask_the_frame_to_read_the_account_again`; `the_row_asks_first_then_offers` |
| T2.1c | the header comment reworded | R2 (D9's sentence superseded) | `reviewer` |
| T2.2a | the deciding function | R4, R5 | `plans_only_for_an_ended_or_absent_membership` |
| T2.2b | refresh once a visit, then re-read, then offer | R5 | `the_row_asks_first_then_offers` |
| T2.2c | lede, tick, terms link, buttons, lines as text | R2, R2a, R7 | `the_offer_is_text_yearly_first`, `the_buttons_wait_for_the_terms_tick`, `the_terms_link_opens_through_this_files_own_handler`, `the_plan_buttons_are_start_controls`, `the_row_says_how_to_cancel`; S step 3 |
| T2.2d | a lost session draws its sentence and no buttons | R5; the note's §3 ("nothing … coming") | `a_lost_session_draws_its_sentence_and_no_buttons` |
| T2.2e | one press, fresh read first, the offer shown | R8, R11 | `a_press_is_one_at_a_time_reads_first_and_sends_the_offer_shown`, `a_refusal_says_the_servers_sentence_and_asks_again`; S step 4 |
| T2.2f | the two-minute wait across visits | R8, R11 | `the_buttons_stay_off_for_the_whole_wait`, `the_wait_survives_leaving_settings`; S step 4 |
| T2.2g | redraw on the owed flag | R7 | `the_plan_buttons_are_start_controls`; S step 6 (a) |
| T2.2h | nothing stored; no figure; no money-back word | R2, R2a; D2 (A3) | `the_row_holds_no_price`; `ui_plans.rs:142-150` |
| T2.2i | only the three commands, `open_policy` and the re-read | R6 | `only_the_membership_commands_are_called` |
| T2.3 | the script tag | R1 | `the_section_sits_in_membership` |
| T3a | `docs/reference/app.md` | the note's T3 | `reviewer` |
| T3b | `HANDOFF.md` | the note's T3 | `reviewer` |
| CR1, CR2 | `reviewer` and `contract-reviewer` on T1's and T2's diffs | R10 | the four reports |
| CR3 | `reviewer` on T3's diff | the note's T3 | the report |
| CR4 | the branch's file list | the note's §3 (the unchanged files); R10 | the report |
| S | the staging proof | the note's §5; A3 (steps 3 and 5 record the sentence) | S's report |
| C | Quinn reads S's report, then the merge | the note's §6 checkpoints | Quinn's word on the report |
| G | the guard in production | A2; R11 | the main session's read, once Quinn authorizes the connector |
| M | the money-back sentence in production's catalog before the tag, or in the tag's own billing-function deploy | A3; question 1 | the main session's read, once Quinn authorizes the connector |
| P | the production proof, unpaid, on the commit T0.6 picks | the note's U2; question 2 | P's report |
| V | the tag | A4; R10 | the release's assets |

## 6. The proofs

Both proofs are run by the main session, alone, through the page only, on a scratch profile and a scratch vault. No
subagent holds a session. Each report goes to `docs/reports/`. Scratch accounts are made by emailed code, and no report
names a person or an address.

### S. Staging first (the note's §5, `:456-489`, as written, plus four additions)

- **S0, added.** Before step 1, the main session records which commit staging's `billing-checkout` and
  `stripe-webhook` were deployed from. It also records whether they carry the guard and the money-back change. The
  proof reads whatever staging serves, and the report says what that was.
- **S1 to S8** are the note's steps 1 to 8, unchanged: set up, end it, the row, choose again, entitled, refusals,
  logs, clean up.
- **S3, added.** The report quotes the yearly line's money-back sentence as staging served it, and says whether it is
  today's (`price_catalog.ts:113`) or the amendment's.
- **S5, added.** The report also quotes the confirmation mail's money-back line (`stripe-webhook/handler.ts:204`).
- **S5b, added** (the note's U1, which names §5 as its check, `:579`). Open Manage subscription, set the new yearly
  subscription to cancel at the period's end, then open it again. Record whether the portal offers to undo the cancel.
  The row must still read Active (R4). Step 8's clean-up ends it.
- **D4. S does not wait for the money-back change.**
  - *Reason:* no code here depends on the sentence (D2). The money-back change proves its own sentence on every surface
    that shows it, this section among them if this item has merged by then. That point is named here for that
    change's author.
  - *Recommendation:* run S as soon as CR passes.

S needs Quinn for one thing: logging the Stripe CLI in, in test mode (the note `:459`). It moves no real money.

### P. Production, on Quinn's word (question 2 in §10)

**Waits for Quinn's word.** It runs after gate G and before the tag. It uses a dev build of the merge commit, or of
the commit T0.6 picks, at the compiled-in production defaults (`account.rs:15-19`), Quinn's own card, and no payment.
Its reads of production's tables (steps 1, 2 and 5) go through the `supabase-prod` connector once Quinn authorizes it,
read only (§4, "G and M").
1. **Set up.** Make a scratch profile and vault, and a scratch production account by emailed code, using an address
   Quinn supplies. Subscribe through the wizard to Every 4 weeks. It is a trial, so nothing is charged. Read back
   `trialing`.
2. **End it at once.** Quinn does this in live mode, or the CLI does it on Quinn's word. Read back `canceled` in
   Stripe and in `entitlements`.
3. **The row.** Settings, then Membership: "Ended, Every 4 weeks", the plans, and both buttons waiting for the tick.
   Quote the yearly line's sentence.
4. **The page.** Tick the box and press Yearly. Stripe's live page should read "Subscribe to Knowlu", show the price
   due today with a tax line, offer "Subscribe", and say nothing of days free. That settles the note's U2 (`:580`).
   **Do not pay.** Close the page.
5. **The wait runs out.** After two minutes the section says "Still not subscribed. When the payment page is done,
   choose a plan again." and the buttons return. `consents` has gained one `auto_renew` row, and no `tos` or `privacy`
   row.
6. **Logs.** No Stripe id, request path or address appears in the app's lines.
7. **Clean up.** Run Delete my data, then remove the scratch profile, vault and credentials, and read back. What stays
   on production is what v0.4.1's proof left (`HANDOFF.md:126-128`): a deletion tombstone, consent rows with no account
   id, webhook event rows, one live-mode Stripe customer, and whatever Link keeps.

*Not in P:* a paid return. A returning account has no trial (R3), so paying would charge Quinn's card, and the refund
would cost the Stripe fee. The paid path is proven in the sandbox (S4 and S5).

## 7. Stop conditions

1. **A test this plan calls unchanged fails.** That covers `ui_plans.rs`, `ui_wizard.rs`, `ui_settings.rs`'s existing
   pins, any test in `app/tests/account.rs`, and any engine or reference test. Stop: the change is wrong.
2. **A contract-list file needs an edit.** Stop and re-plan. Under R10 the item then queues behind B2 and C1
   (`:302-304`).
3. **A T1 test touches the real Credential Manager without T1a's sign-off, or `app/tests/membership.rs` is read as
   one of the contract list's tests** (U2, answered no at round 1). `test-writer` stops and hands back to
   `contract-engineer` (Opus 5.5, xhigh), naming the test (`.claude/agents/test-writer.md:21`) or the file (`:20`).
   `contract-engineer` then signs it off or writes it.
4. **B2 or C1 changes `open_in_browser`** (`account.rs:646-669`) before this item merges. Rebase on it. If what it
   does with a web address changes, stop and re-plan (the note's U4, `:582`).
5. **New code names `PENDING_TARGET`, `checkout_offer`, `open_checkout` or `entitlement_now`, or writes the vault.**
   Stop (R6).
6. **S or P shows any of these.** Stop and report:
   - a trial on a returning account's page;
   - more than one `auto_renew` row per page opened;
   - a new `tos` or `privacy` row;
   - a refused slot as the last run;
   - a Stripe id, request path, address or token in the app's lines;
   - plans for `active`, `trialing`, `past_due` or a tester.
7. **S or P shows two live subscriptions on one account.** Stop. Refund and cancel by hand on Quinn's word
   (`cloud/supabase/README.md:191-205`), and take it to Quinn.
8. **B2 merged before the guard reached production.** This item does not ride that tag (§1, answer 2).
9. **Gate G is not met for any other reason when the tag is ready.** The same.
10. **Gate M is not met,** if Quinn takes question 1. The same.
11. **P's live page offers a trial to the returning account.** Stop before any tag. The server's one-trial rule
    (R3; `billing-checkout/handler.ts:314-318`) has broken.
12. **The build P would use carries a `TOS_VERSION` or `PRIVACY_VERSION` the live site does not publish** (T0.6).
    Do not run P on it: a sign-up would record consent to a version nobody can read, and Delete my data leaves those
    consent rows on production (`HANDOFF.md:126-128`). P runs on the last commit before B2's merge that contains this
    item, or waits until after the tag's site deploy.

## 8. What must not break

**From the note's §3 (`:339-362`), with each check as read here:**

| Must hold | Held by |
|---|---|
| The app holds no price | `ui_plans.rs:142-150` scans every shipped script, the new one included; `the_row_holds_no_price` |
| Membership's frame shows no price and no "Renews" | `membership_shows_no_price` (`ui_settings.rs:53-76`) reads `js/pages/settings.js` and `css/settings.css` (`:12-13`, `:57`); the `:107` pin reads `settings.js` alone. Neither reads `rejoin.js`, so `the_row_holds_no_price` covers it |
| The wizard and the sheet are unchanged | their files are not in the diff (CR4); `ui_plans.rs` and `ui_wizard.rs` pass unchanged |
| No `tos` or `privacy` consent from this path | `checkout_sends_nothing_unless_the_privacy_read_is_accepted`; S5; P5 |
| One payment page at a time, across visits | `the_wait_survives_leaving_settings`; S4 |
| No refused slot | `a_slot_starts_only_on_the_turn_to_entitled_under_the_ticks_guard` |
| `account_status` makes no network call (`account.rs:1175-1178`) | `account.rs` is not in the diff |
| The commands write only `entitlement.json` and `privacy.json`, never the vault | `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was`; the reviewer reads that `membership.rs` calls no vault write |
| One trial per account, and every refusal, stay the server's | `the_trial_is_fourteen_days_on_a_first_subscription_only` and `an_account_with_a_live_subscription_is_refused` (`billing-checkout/handler_test.ts:304-344`), unchanged |
| Settings' pinned words | "Manage subscription" (`ui_settings.rs:161`), "Through <date>" (`:108`), no "Renews" (`:107`) |
| No single-user assumption | `the_commands_use_the_vaults_session_never_the_pending_one`; generated targets in every test |
| Nothing shown as "coming" | `a_lost_session_draws_its_sentence_and_no_buttons`, `plans_only_for_an_ended_or_absent_membership` |
| No frozen reference touched | no engine file and no fixture in the diff |

**Added by this plan:**
- **No string in `rejoin.js` names money, a guarantee or a refund** (D2; answer 3). When the money-back sentence
  changes, no app file and no app pin has to move.
- **The period's end is said on the student's own day** (#117; `ui_settings.rs:116-123`). T2 does not touch
  `periodEnd`.
- **Open folder keeps working** (#101): its pin (`handler_lists.rs:129-140`), and every other test in that file, pass
  unchanged.
- **The gate:** `cargo build --workspace` and `cargo test --workspace` from the root, 0 warnings apart from the
  accepted `.rsrc` line, and CI green (`CLAUDE.md`, "Gates and conventions").

## 9. Unverified, with the check that settles each

The reviewer should start here.

| # | Claim | Settled by |
|---|---|---|
| U1 | The money-back amendment's landing, from the draft's §5. It rides B2's one terms version in v0.4.2 if Quinn signs before B2's terms text is final (item 3; its question 2), with its deploy in B2's order, the page at the tag and then the billing functions (item 4). If it misses B2, it takes the next terms version with its own email and ask (item 3). Its words are proposals, **Quinn words this**, and the draft is **UNSIGNED**. | Quinn's signature and the draft's question 2, read at T0.4. They decide gate M (question 1). |
| U2 | **Answered at round 1: no.** `contract-engineer.md:5-8` names the list's tests beside the modules they guard, "the oracle, sync, entitlement and frozen-fixture tests"; the entitlement test is `engine/tests/entitlement_gate.rs`, which is not touched. `app/tests/membership.rs` is not on the contract list. `test-writer.md:21` still brings `contract-engineer` in, through T1a. | Settled. Stop condition 3 stays as the fallback. |
| U3 | **Settled from the code.** With nothing stored, `load_session` answers wincred's `NotFound` as it came (`account.rs:129`): "no credential '<target>' in Credential Manager (error <code>)" (`engine/src/wincred.rs:119-120`). The section draws it as given, so that sentence names the profile's credential target. | Settled. T1's test asserts `session_ok` only. |
| U4 | Under R5's step rule, a token that was read but that `/entitlement` refuses (a 401 at `account.rs:985-988`) gives `session_ok: true`. The plans then draw beside the cached status, and a press fails visibly with the server's sentence (R7 stops before checkout). No wrong door opens, but the plans show on a session the server has just refused. The note decides it this way (`:158-176`), and this plan builds it as decided. | `reviewer` reads it against R5's "only on a session that works". If it should change, that is a note change and goes back to Quinn. |
| U5 | **Settled from the code.** `release.yml:294-298` is the `cloudflare/wrangler-action` step, `pages deploy site --project-name knowlu --branch main`, and `:292-293` say `site\releases\` then holds the versioned installer, `Knowlu-setup.exe` and `latest.json`. So a `v*` tag publishes the site and the app in one step, and the billing functions go after it, as the B2 note's D12 orders (`:562-568`). | Settled. Answer 2's consequence (§1) holds. |
| U6 | The note's U1 (the portal's undo), U2 (live mode's wording for a return) and U3 (the CLI's cancel at once). | S5b; P4; S2. |
| U7 | Whether the guard reaches production before B2 merges. | T0.3 and gate G. |

## 10. Questions that are Quinn's

These are new, raised by the money-back ruling and by the production proof. Answers 1 to 4 are not asked again.

1. **If the money-back change misses B2's terms version, should this section wait for it?** This is the one case
   where gate M bites. If the change rides B2 and B2 rides the tag, the new sentence goes out in that tag's own
   billing-function deploy and gate M is met with no wait (the draft's §5 items 3 and 4; U1). If it misses B2, it
   needs a terms version of its own after B2's, and gate M would hold this section until that version is live.
   - *Recommendation: yes.* This section then takes the next tag, the same fallback as answer 4.
   - *Reason:* this section is the one screen built for returning accounts. They are the accounts your ruling most
     often excludes: one that has paid yearly before gets no money-back on its return. Until the sentence changes,
     that screen tells them "30-day money-back guarantee on each yearly charge" (`price_catalog.ts:113`), and you ruled
     out an exception by hand.
   - *The cost:* in that case this section misses v0.4.2.
   - *The other choice:* ship regardless. Until the terms change, the published terms cover a returning account's
     yearly charge anyway, except within 12 months of a money-back (`site/terms.html:97`). Production holds only your
     two accounts (`HANDOFF.md:173-174`), so nobody is in that case today.

   Quinn, 2026-12-02: "Yes, wait (Recommended)"

   Quinn also answered the draft's question 2 with "Yes, with B2 in v0.4.2 (Recommended)", so the change is expected
   to ride B2's terms version and gate M to be met with no wait. Gate M still applies if the change misses B2.
2. **Should the production proof (P) stop at Stripe's page, on your card, without paying?**
   - *Recommendation: yes.*
   - *Reason:* it settles how live mode words a return (the note's U2) and moves no money, since the first checkout
     is a trial and the second page is left unpaid. A paid return would charge your card at once, because a returning
     account has no trial, and refunding it costs the Stripe fee. The paid path is proven in the sandbox.

   Quinn, 2026-12-02: "Yes, stop before paying (Recommended)"

## What round 1 changed

The review (`docs/reports/2026-12-02-rejoin-plan-review.md`) and its fact-check, one line per finding:
- **I1** (no `contract-engineer` sign-off for credential tests): added T1a, its ledger row, `contract-engineer` under
  "Who runs what", and stop condition 3 now names `test-writer.md:21`.
- **I2** (D3 stated which terms govern a refund): D3's last sentence is cut; it now points to the draft's question 4
  and its README check.
- **I3** (P could record consent to unpublished versions): added T0.6, its ledger row, stop condition 12, and P's build
  is the commit T0.6 picks.
- **M1** (the draft exists): the header paragraph, the reading of answer 3 (now the draft's P12a), the closed catalog
  point, a pointer to the draft's §3 and §6 in place of the table, U1 from the draft's §5, and question 1 narrowed to
  the amendment missing B2.
- **M2** (gate M's summary): §0 step 7 matches §4, the M ledger row too, and §4 says why M accepts the window and G
  does not.
- **M3** (no one sequences B2's merge): T0.3 holds B2's merge until the guard is in production, or tells Quinn first.
- **M4** (production reads need Quinn): §4 "G and M", T0.3, P and §0 say the reads wait for Quinn to authorize the
  `supabase-prod` connector.
- **Fact-check, merges since `d550ea45`:** seven, with #99 and #108 added.
- **Fact-check, the helpers:** eight, with `Cleanup` and `assert_the_profiles_request` added; the `Drop` rule names
  `Cleanup`.
- **Fact-check, cites "moved":** the three `ui_settings.rs`/`ui_plans.rs` rows leave the table; §2 says they start at
  the `#[test]` line and did not move.
- **Fact-check, §8's Membership row:** it now says which files each pin reads.
- **Fact-check, "four steps":** the ledger says five (`account.rs:995-999`) and notes the note's `:186`.
- **Fact-check, the model map:** "Who runs what" and D1 cite the checked-in agent files and `CLAUDE.md`; `docs-keeper`
  is Sonnet at medium, as its definition gives.
- **Fact-check, the draft exists:** as M1.
- **Fact-check, the table misses places:** the table is gone; the draft's §3 is the one inventory (M1).
- **Fact-check, `test-writer.md:21`:** as I1.
- **Fact-check, U3:** settled from `wincred.rs:119-120`, in §2 and §9.
- **Fact-check, U5:** settled from `release.yml:292-298`, in §9.

## What round 2 changed

The re-review (`docs/reports/2026-12-02-rejoin-plan-rereview.md`) and Quinn's answers, one line per item:
- **N1** (`docs-keeper` below the map's level): "Who runs what" now says the dispatch's map governs where it differs
  from a definition; `docs-keeper` runs at Sonnet 5.5, high, in that list and in T3, with the effort passed by hand.
- **N2** (the §1 row for the note's `:146`): the row now says the amended P12 governs every account from the tag,
  whatever terms it accepted, by Quinn's answer to the draft's question 4 ("New rule for everyone at once").
- **N3** (the hold on B2's merge lived only here): T0.3, and its ledger row, record the hold in B2's PR description
  and under `HANDOFF.md`'s v0.4.2 heading until the guard is read in production or Quinn has been told.
- **Question 1:** Quinn's answer is recorded under it, with the draft's question 2 answer, so gate M is expected to be
  met with no wait.
- **Question 2:** Quinn's answer is recorded under it; P stops at Stripe's page without paying.
