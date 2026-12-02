# HANDOFF — where Knowlu stands and how the next session runs it

**Rewritten 2026-09-09 (evening) by the session that signed the spec, ran cut day and executed C0
Tasks 1–3. Facts refreshed 2026-10-18 for session 5 (the friends-MVP push): the lane table in §2,
the counts, §3's Integrate items and the Pilot measure; the session-5 plan is
`.superpowers/handoffs/2026-10-18-START-HERE-session-5-mvp.md`. §1's top block
refreshed 2026-11-20 for the v0.4.0 release and again 2026-11-27 for the v0.4.1 pricing lane (the two
bullets that name v0.4.1, the pilot form and legal-pages bullets, the small-items list, the production line,
§2's L6 row, the Launch price lines, the Pilot's terms line, the Versions bullet, the C1 block's dated note and
§4's production-parity and C1b rows), and again 2026-11-30 (the v0.4.1 sub-bullets dated that day, the Versions
bullet, the "Ruled, not yet signed" bullet, and the lines reworded to drop a local path, a profile id and a grant's
name), and again 2026-12-01 for the v0.4.1 release (the prices bullet's switch sentence, the v0.4.1 bullet's opening,
its three sub-bullets from "Released" to "Left from §8 C" where "What remains" stood, the findings line, the
first-in-v0.4.2 list, the after-the-tag bullet's heading, the Production sub-bullet, the v0.4.1 line that opens §1
and the v0.4.0 block's `latest.json` clause), and shortened on 2026-12-01 (the C-series record of §1 and the 2026-09-29 lane table and streams table of §2 moved verbatim to `docs/reports/2026-12-01-handoff-history.md`; the session-5 table of 2026-10-18 and the lanes paragraph of 2026-09-30 in §2 stay, since its L1, L5 and L11 T6 rows are still open and the signed amendments cite its 2026-10-16 paragraph), and refreshed 2026-12-02 for the state of v0.4.2 (the v0.4.2 block that opens §1, the findings, first-in-v0.4.2 and small-items bullets, and the `authGetUser` row of §4), and again 2026-12-02 for the build-first steer (§1's bullets "How the work runs now", "Being built now", "Parked until one pass before the pilot" and "The rejoin", and §3's RESUME line; after its review, the contract-list check in §1's opening line, the money-back sentence and follow-up (a); the refresh also gave §1 its opening heading, the merged bullet's "After the small fixes" sentence, the "Signed by Quinn" and "Answered by Quinn" bullets, the rewritten open-PRs bullet and the staging bullet's guard and site clauses, removed the "Left before the tag" bullet and closed follow-up (g)), and again 2026-12-02 for Quinn's answers on the drafts, the v0.4.7 and v0.4.8 specs, three CLAUDE.md edits and Disconnect (§1's "Parked until one pass" bullet, its T16 clause in "Being built now", a new "Answered by Quinn" sub-bullet, and the "Ruled, not yet signed" bullet's draft A clause).** Read this whole file, then `CLAUDE.md`, then `docs/specs/2026-09-09-knowlu-cloud-design.md`
(signed; §11a holds the rulings made after signing), then the plan you are executing. Everything
older under `docs/` is history or design authority from the previous repository (`PROVENANCE.md`).

---

## 1. State, in facts

▶ **2026-12-02: v0.4.2 is not tagged, and no work waits for a tag** (the newest tag is `v0.4.1`). Facts are from `git log origin/main` and `gh pr view` (repo `quinnhall07/knowlu`); dates are UTC; the ids are the roadmap's (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md`, its v0.4.2 row and table); each PR's body names its review reports; no PR edits a file CLAUDE.md's contract list names (`git diff --name-only d550ea45 d3374b64` over the contract list prints nothing).
- **How the work runs now.** Quinn's steer, and one answer, of 2026-12-02:
  - Quinn, 2026-12-02: "It should be noted; nothing we do waits on accounts. There are no users UNTIL the pilot, so our focus should be implementing fast."
  - Quinn, 2026-12-02: "In fact, going forward, can we just forget about terms of service, privacy policy, and specific wording? I just want to make the product how I want and make it well. Then, before the pilot, we can work out what needs to be updated."
  - Asked whether finished work waits for a v0.4.2 release or merges as it passes review. Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"
  - So finished work merges to `main` on green CI and a passing review. Nothing waits on accounts, the terms, privacy wording or a tag; the roadmap's
    rule that a release's work is held until the release before it is tagged (its constraint 2) no longer holds work back. Every tag is still asked of Quinn.
- **Being built now (in flight, not done):** v0.4.3 on two branches, `feat/v043-read-model` (T1, T3, T8, T11, T2, T4, T14) and `feat/v043-records-settings`
  (T10, T9, T5, T6, T7, T12, T13), each then reviewed; T15 "End this class" follows both; T16 (the macOS job) no longer waits for Draft A's signature (Quinn's answer, below), and its M-03 plan still needs its one review first. The site environment's
  tasks 1 and 2 on `ci/site-environment`; its step 0 reads are done (the Cloudflare pair are repository secrets; no `site` environment exists; `release`
  allows only `v*` tags; `test` is a required check). The guard: its sandbox read G0 is done with no stop condition
  (`docs/reports/2026-12-02-guard-g0-sandbox-read.md`, on `feat/v042-guard`) and its build is running. The plans for v0.4.4 and v0.4.6 are being written.
- **Parked until one pass before the pilot** (Quinn's second quote above). The one list the pass starts from, with Quinn's answers so far and what is
  open, is `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`: the privacy bump B2 with its terms half (spec #103, no plan); terms re-acceptance C1
  (#105, open, no plan); the money-back amendment's consequences; the terms email, the account counts and the 14-day notice; the lawyer's list; Google's
  submission, which waits for the privacy page. None of them holds the work above.
  Draft A, the Mac (#113, open, unsigned), and Draft C (not written) are listed there too. Changed 2026-12-02: Quinn answered the question this paragraph held
  open (the controller's reading of the steer, put to Quinn the same day). Asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in),
  Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass."
  So no build task waits for Draft A or Draft C to be signed: v0.4.4's login panel (T9a, T9b step 2) and release, v0.4.3's T16 and the M-03 plan, and v0.4.4's T10c
  are built on Quinn's rulings. Both texts are written and signed in the pre-pilot pass (Draft C is still not written). The M-03 plan still needs its one review before it is built.
- **The rejoin** (`docs/plans/2026-12-02-rejoin-after-membership-ends-plan.md`, #121): not started; no branch holds it. Its tag waits for gate G, the guard's
  G2 and G7 in production (the plan's answer 2).
- **Merged to `main` on 2026-12-01:** #95 the incident plan, `docs/reference/incident-plan.md` (C14); #96 the cloud's sign-in check answers 503 when the auth
  service fails, not "signed out" (H-11); #97 billing and last-resort logs carry no request path, id or error message (finding 9 of the S1 report); #99 the Done
  tab lists closed tasks only, with their real title and class, and a class page lists its done tasks (S-02, H-13, F-19); #100 five console fixes (S-01, S-03, S-04,
  S-05, H-12, H-14, H-15, H-17) and `fmt.js` reading UTC stamps; #101 Settings' Open folder (F-24).
- **Merged on 2026-12-02:** four design notes, no code: #102 the second-subscription guard, #103 the privacy bump B2's spec, #104 `site.yml` on its own environment,
  #106 choosing a plan again after a membership ends. Fixes: #107 a body that is not a JSON object answers 400, not 500; #108 two cosmetic leftovers from the Open
  folder review; #109 the site's FAQ says the day is ranked on the computer (C28); #110 an auth outage stops the engine's judge arm after one probe; #111 every
  shown time in 12-hour form, and the `t20` fixture check passes again (BR-04's remainder); #117 Settings says a membership period's end on the student's own day; #118 the tray's Open vault folder
  checks the folder exists before opening it. Two more documents, no code: #114 the v0.4.3 design note with its three one-page plans, and #115 the v0.4.4 spec (sources in the console).
  After the small fixes, the same day: #98 (every agent names its model and effort, and CLAUDE.md's model section), #112 (Draft D), #116 (the v0.4.6 spec with
  Quinn's eight answers), #120 (the guard's plan), #121 (the rejoin's plan), #122 (the site environment's plan), #123 (the money-back amendment) and #124
  (Quinn's answers in the v0.4.3 note and the v0.4.4 spec).
- **Signed by Quinn, 2026-12-02:** Amendment 2026-11-21d, the new semester (Draft D), entered at the end of the cloud design (#112).
  Quinn, 2026-12-02: "I sign Draft D as worded"
  And the money-back amendment (`docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`, #123): signed, but its entry into the cloud design and every
  consequence (the terms page, the catalog line, the homepage line, VISION, the README check, and the four lane notes) wait for the pre-pilot pass; until then the published terms stand.
  Quinn, 2026-12-02: "I sign the money-back amendment as worded"
- **Answered by Quinn on 2026-12-02, each recorded in its document:** the guard's note (8 questions) and plan (2: the guard's production deploy carries #96, #97
  and #107, and the notice line below); the rejoin's note (4) and plan (2); the site environment's note (5) and plan (4); Draft D (6); the v0.4.6 spec (8);
  the v0.4.3 note (5); the v0.4.4 spec (8). The guard's notice line:
  Quinn, 2026-12-02: "This refund is for our mistake. It is not a money-back refund."
  Later the same day, Quinn answered these (each recorded in its document, which says where):
  - Drafts A and C: "Build on my rulings, sign later (Recommended)" (the "Parked until one pass" bullet above; the parked note's sections 4 and 5).
  - The v0.4.7 spec (`docs/specs/2026-12-02-open-on-a-task-design.md`), question 1, where Open shows: "Details and Lock in only (Recommended)"; question 2, a school-system task with no page of its own: "No Open (Recommended)".
  - The v0.4.8 spec (`docs/specs/2026-12-02-calendar-own-things-design.md`), question 1, may a student change a class's days, times and room in its Details and keep their version: "Yes (Recommended)"; question 2, may "No" also apply to an event from their own calendar that they never added: "Yes (Recommended)".
  - Three small CLAUDE.md edits, all approved: "Contract list gains links.rs" (v0.4.7: `engine/src/links.rs` and `engine/tests/task_links.rs` join the contract list); "commitments names --add, --skip" (v0.4.8: the commitments line also names `--add` and `--skip`, which write as the student and exit 2 on bad input, like `--confirm`; the v0.4.8 spec's question 3); "Two pointers reworded" (v0.4.4 plan section 11 question 2: the engine reads credentials through `credstore.rs`, `wincred.rs` on Windows; `entitle::app_data_base()` decides the base that `state::app_data_root()` builds on). The main session makes each edit in the lane PR that needs it; none is made yet.
  - v0.4.4's plan, section 11 question 1, a Disconnect for zyBooks and VHL in Settings: "Next release (Recommended)", whose description read: "v0.4.4 is already long; Disconnect gets a short design note of its own and ships in the next release with room."
- **Open PRs from the earlier list:** #105 (C1) and #113 (Draft A), both parked (above).
- **Staging holds every cloud change** (#96, #97, #107): all 27 functions deployed from `main` at `3c7d6131` on 2026-12-01, and six again (`telemetry`, `issues`,
  `billing-checkout`, `events`, `judge-rules`, `gmail-read`) at `fd42a96d` on 2026-12-02; the smokes are comments on #96, #97 and #107. **Production holds none of
  them:** each PR says production waits for Quinn's word, the guard's production deploy will carry all three (its plan), and the last production deploy recorded here is the four functions of 2026-11-30 (below). **The site's
  C28 wording is on `main` and not deployed**; it rides the site environment's first run, and until that run knowlu.com changes only with a tag (below). The app and engine changes (#99 to #101, #110, #111, #117, #118) reach students with the tag.
- **Seen live, 2026-12-01:** a dev build of #99, #100 and #101 on a scratch profile pointed at staging, driven through the page only: the Done tab and a class page's
  done list, Lock in's Start next, the clock, "Since", the Read formatter and Open folder (comments on #99, #100, #101). **Seen live, 2026-12-02:** a dev build of `main` at `fc991977` on a scratch vault: no page shows a raw
  or 24-hour time, and a due change reads by the date rule on Home's What changed and in Details' History (comment on #111). **Not seen live:** #110 (staging cannot produce an auth
  outage), #117 (it needs a member whose period ends near midnight UTC) and #118 (the tray cannot be driven without keyboard or mouse input).
- **Follow-ups found** (not started unless marked closed): (a) `app/src/account.rs` (about line 2303) reads any 503 from `google-connect` as "Google sign-in is not available right now"; it should match the exact
  not-configured body (#96's follow-up). The file is on the contract list; it waits for the next `account.rs` Contract task, v0.4.4's (the roadmap's constraint 4). (b) Closed by #118: the tray's Open vault folder checks the folder exists first and keeps its
  one `explorer.exe` call, so the pin in `app/tests/account.rs` did not change. (c) Closed by #117: of the three places named, only `pages/settings.js`'s period end held an
  instant; `carried/deck.js` and `carried/mail.js` hold plain dates. A mail card's date is the message's UTC day by design (`engine/src/mailreconcile/rules.rs`, `message_day`);
  whether it should be the student's own day is an open engine question.
  (d) `app/tests/commands.rs::a_write_waits_for_the_vault_lock_a_sync_would_be_holding` failed on timing under load twice on 2026-12-01 (waits of 123.7 and 136.6 ms against its
  150 ms floor, in the open-folder re-review) and passed alone; a flake to loosen if it recurs. (e) `ci.yml` runs no `scripts/ui-fixture` check, which is how `t20` went red unseen.
  (f) Every `--vault` launch writes the autostart entry for that profile (found in #101's live check). (g) Closed: the guard, rejoin and site environment plans
  are merged with Quinn's answers (#120 to #122); B2 is parked, and C21 (the console facts the privacy page states, B2's D16, which wait for Quinn's dashboards) with it. (h) Seen in the 2026-12-02 live check, unchanged by #111: Details' Start by shows the engine's `12/3` form, not the date
  rule, and the record sentence on Home's What changed and in History is the engine's own, with the note's file path and "(actor via dashboard)" in it; whether to reword either is a design question.

▶ **2026-12-01: v0.4.1 is released** (the pricing lane; tag `v0.4.1` on `de2c354d`). Its record is the v0.4.1 bullet below; the v0.4.0 block that follows is kept as written.

▶ **2026-11-20: v0.4.0 is released.** Tag `v0.4.0` is on `ef87fcc9` and was pushed 2026-11-20 (21:54Z, on Quinn's word).
- **What shipped:** the new UI on today's engine (the calendar read-only, Ask hidden, a frameless window).
  - PR #80 (merged 2026-11-19, `04c5f85f`) carried the whole of `feat/v0.4.0-ui`, the brand app and tray icons
    included (`96e927d1`). PR #81: the installer's brand icon (`0b5111c7`). PR #82: knowlu.com's live pilot page
    ported into `site/` byte for byte (`ef87fcc9`), so a `v*` tag no longer rolls the site back.
  - Design and plan: `docs/specs/2026-11-17-v0.4.0-new-ui-design.md` and `docs/plans/2026-11-17-v0.4.0-new-ui-plan.md`.
    The reference for what shipped is `docs/reference/app.md` (the window, `ui-ready`, the static layout, the
    fixture harness) and `docs/surface/anatomy.md` §3.17 (the engine's new `courses` region).
- **Proof:** the live proof on staging and Quinn's hand check passed 2026-11-19. The workspace gate on the icon branch (`b39f2744`, 2026-11-19) was
  3385 passed / 0 failed / 3 ignored, with `.rsrc` the only warning; CI on `main` was green on `ef87fcc9`.
- **The release:** `release.yml` run 44824405471 succeeded. GitHub Release v0.4.0 carries
  `Knowlu_0.4.0_x64-setup.exe` (6,880,456 bytes), its `.sig` and `latest.json`; `knowlu.com/releases/latest.json`
  reads 0.4.0 (0.4.1 since 2026-12-01, below); the live homepage was unchanged by the deploy.
- **The price:** the cloud design's Amendment 2026-11-10 (signed 2026-11-11) and Amendment 2026-11-17 (signed
  2026-11-20) are on `main` (PR #83, merged 2026-11-20, `135ebe94`). In one line: $12.99 every 4 weeks
  or $84.37 once a year, 14 days free, a 30-day money-back on the yearly plan, Link as seller of record, tax
  added at checkout, no Pell price for now, and the old plans retired because there are zero customers (Quinn, 2026-11-20),
  with prices built to change later. The switch was v0.4.1: production's billing functions sell these prices since their deploy on 2026-11-30, and
  released builds since the tag on 2026-12-01; the live checkout page says "Sold through Link" (Managed Payments is in
  effect in live mode and in the Stripe sandbox). A 4-week charge the student did not mean to make
  is refunded in the four cases of P15.
- **v0.4.1 is the pricing lane (Contract): released 2026-12-01.** Quinn ruled
  2026-11-19 that billing moves in v0.4.1, not v0.5.0. Its note `docs/specs/2026-11-19-v041-pricing-design.md` and
  plan `docs/plans/2026-11-19-v041-pricing-plan.md` are on `main` (PR #87). The lane was PR #91, branch
  `feat/v0.4.1-pricing`, merged 2026-11-30 as `de2c354d`; the tag `v0.4.1` is on that commit. What it holds and how it ended:
  - **Merged into the lane branch:** every build and review task: T0 to T5, T6a, T7, T8, T10, T11, T1b, T1c, T1d, T1e
    and T1f (T5: the lane's commits labelled `t05a` and `t05b` are the terms version with its tests and the subscribed
    page; the plan's own T5b, the terms re-acceptance, did not run and is not needed, because T0 found no production
    account that is not Quinn's, so step 12 of the plan's §8 C applies, unless step 7's re-count finds one; T1c: the checkout sends no `custom_text`; T1d: deleting an account reads Stripe first, so a former
    subscriber can delete; T1e: the webhook sends Knowlu's own confirmation when someone subscribes; T1f: the trial
    reminder decides on what Stripe says now and names a promotion code). Not done: the lane's final delta
    review, PR #91's body and T9 (the production steps, the pre-tag live proof and the tag).
  - **The staging proof passed 2026-11-27** (S1, Managed Payments, and S2, the price-change rehearsal), on a build
    with T1c applied: `docs/reports/2026-11-27-v041-s1-managed-payments.md`. It found that Stripe refuses
    `custom_text` under Managed Payments, which refused every checkout press until T1c. It was driven through the
    app's DOM on scratch profiles, so it is also the lane's live run of the student journey against staging.
  - **D8 was ruled 2026-11-27.** Managed Payments stays and the checkout sends no `custom_text` (T1c, merged into
    the lane the same day). Stripe's own page states the trial, the price, the first charge's date and "until you
    cancel"; the app's Subscribe step states how to cancel and the yearly guarantee (the note's paragraph under D8).
  - **The subscribe confirmation was ruled 2026-11-27 and built (T1e, merged 2026-11-28).** The terms promise
    "When you subscribe: a confirmation you can keep" (`site/terms.html:90`), and neither Knowlu nor Stripe sent
    one. Knowlu now sends its own on `checkout.session.completed` (the note's D6b). Proven on staging: four sandbox
    checkouts, one confirmation each, with a promotion-code line when a code applied (the report's addendum).
  - **The trial reminder was changed 2026-11-28 on Quinn's word (T1f, merged 2026-11-29).** It reads the subscription
    from Stripe before it decides (the report's finding 3: a trial ended by hand had sent a reminder with the old
    date), sends nothing when the trial ends within the hour, and adds the promotion-code line when a code applies
    (the note's D6, dated additions). **Proven on staging 2026-11-30** (the report's second addendum): a trial ended by
    hand got no reminder, a trial with a promotion code got the reminder with the promotion line, and a trial
    ending in 30 minutes got none. Stripe sent no event for a trial cancelled in the portal, so that rule rests
    on its unit test.
  - **Released, 2026-12-01 (the plan's §8 C and D, each step on Quinn's word):** production was read first and
    equalled the 2026-11-21 read; Quinn's own old-price subscription was replaced by a comp grant and cancelled;
    PR #91 merged; Quinn's live-mode Stripe checklist was done (the live endpoint sends the six events, the two
    prices exist, the old ones are archived); the two price variables were set and four functions deployed from the
    merge commit (`billing-checkout`, `stripe-webhook`, `billing-jobs`, `account`); Quinn answered yes to the
    note's §8 items 11 and 12 (2026-11-30). **The pre-tag live proof passed on production**, on a scratch account with
    Quinn's own card and a promotion code Quinn supplied: an old build's request is refused with the update
    sentence, the offer shows both prices and the terms of 2026-11-21, both checkout pages read right in live mode,
    the trial started, Knowlu's confirmation and its reminder arrived (the reminder about 2 minutes after the trial
    end was moved to 24 hours out), the cancel read back `canceled` and `DELETE /account` returned 200. §8 D
    passed (CI read 2 tallies, main's line from before the lane, and 0 other), then the tag: `release.yml` built and published, knowlu.com's subscribed and terms pages carry the new
    text, and `releases/latest.json` says 0.4.1. **Not watched:** a real v0.4.0 install taking the update. After the
    tag the two old price variables were unset on both projects (step 13).
  - **Seen in live mode during the proof:** Link mails its own "Verify your email" and its own subscription confirmation
    beside Knowlu's; Stripe itself mailed nothing. Quinn turned Stripe's own trial-reminder email off (Knowlu sends
    the reminder) and keeps the promotion code active for the pilot (the plan's checklist said to deactivate it).
    What the proof left on production: one deletion tombstone, the deleted account's consent rows with no account
    id, its webhook event rows, one live Stripe customer, and whatever Link keeps. Quinn's comp grant, made before
    the proof for Quinn's own account, stays.
  - **Left from §8 C:** step 12 (Quinn's acceptance of the terms of 2026-11-21, recorded by hand on each of Quinn's
    accounts): **done 2026-12-01.** Quinn accepted in writing, then ran one statement in production's SQL editor; read back,
    both accounts carry `tos_version` 2026-11-21 and each has one new `tos` consent row. Step 14 (`site.yml`'s first run) **cannot run as the workflow is written**: the `release`
    environment admits only `v*` tags and `site.yml` runs from `main`, so GitHub rejects the run before its first
    step (tried 2026-12-01 from `main` with `deploy_branch` = `preview`; nothing was deployed and the plan's hand restore
    was not needed). Until that is fixed, a changed page reaches knowlu.com only with a tag, the page step of
    `docs/reference/price-change.md` cannot run, and a lost installer or `latest.json` comes back only by that
    page's hand restore, on Quinn's word. **Quinn, 2026-12-01:** `site.yml` gets its own `site` environment, `main` only, first in v0.4.2
    (below); the `release` environment stays tag-only, because it is what the signing credential trusts.
  - **Open findings of the report:** 4 (no way back inside the app after a membership ends: its design note is on `main`, #106, and the build waits for Quinn's answers).
    Finding 9 (Stripe's refusals logged with a request path that holds an id) is **closed by #97** (merged 2026-12-01; on staging, not on production). Finding 3 (the
    wrong reminder after a trial is ended by hand) is fixed by T1f and proven on staging. Findings
    1, 2 and 10 are fixed by T1c, T1d and T1e, 5 was closed by the release (the live subscribed page says 14 days), and 6 to 8 are observations.
  - **First in v0.4.2 (Quinn, 2026-11-30), none of it holding the v0.4.1 tag** (status 2026-12-02: (a)'s design note is #102, (b)'s is #106, (c) is done in #97, (d)'s design note is #104; the code of (a), (b) and (d) is not started and waits for Quinn's answers to each note): (a) the webhook's guard against a
    second subscription (the note's D5, known limits: two requests in the same instant, or a second checkout in
    the seconds between paying and the webhook's write), with its own design note because it cancels and refunds;
    until it ships, a duplicate is refunded by hand (the cloud README's Billing section, "A refund by hand"); (b) finding 4, a way to choose a plan again inside the app
    after a membership ends; (c) finding 9, the billing functions' logs without the request path;
    (d) added 2026-12-01: `site.yml` on its own `site` environment (`main` only), with its pins in
    `engine/tests/workflows.rs`, then the v0.4.1 plan's step 14. It publishes the privacy page and the updater's files and leaves the environment the signing credential trusts,
    so it is Contract size; its note says whether the `site` environment carries the same reviewer rule as `release`.
  - **Owed by a date (Quinn, 2026-11-30):** the yearly renewal notice the terms promise ("Before the yearly plan
    renews, between 15 and 45 days ahead", `site/terms.html`) is not built. It stays out of v0.4.1 and goes in the
    v0.5.0 billing lane (the note's §7), live by **2027-06-30** at the latest. The first one is due 45 days before
    the first yearly renewal, which is a year after the first yearly checkout at the least. With it comes the
    catalog's check that a yearly `move` gives at least 16 days' notice (Quinn, 2026-11-30); until then the
    runbook states the floor (`docs/reference/price-change.md`).
  - **A published promise the code can miss (Quinn, 2026-11-30):** the terms promise the trial reminder "at least 3
    days ahead" of the first charge (`site/terms.html`). Stripe sends its trigger about 3 days ahead, so a reminder
    whose first send fails and is retried, or one for a trial shortened by hand, arrives later than that (never in
    the last hour, T1f). The published terms stay as they are for the tag; at the next terms change the line
    becomes "about 3 days ahead". Until then a first charge after a late reminder is refunded on request under the
    terms' refund case (c), by the cloud README's "A refund by hand".
  - **Promises in the published terms that no code keeps (the note's D11, marker of 2026-11-30):** when Knowlu
    itself closes an account, the terms promise an email first, a refund counted by the day and the server data
    kept 30 days for an export; if Knowlu closes down, an email at least 30 days ahead and a refund counted by the
    day; and while a charge is disputed it "does not count as paid". All three are kept by hand
    and go to Quinn when they come up. **Never close someone's account with `DELETE /account`:** it deletes at once.
  - **After the merge and after the tag (Quinn, 2026-11-30; both are now due):** once PR #91 merges, the main checkout is brought to
    `origin/main` (its untracked duplicates moved into a dated folder, its hand-applied model section kept, and the
    list of what differs shown to Quinn first). After the tag, this file is shortened in its own docs PR: the C0 to
    C3 history and the 09-29 and 10-18 tables move to a dated file in `docs/reports/`. **Done 2026-12-01 for the C-series record and the 2026-09-29 tables**
    (`docs/reports/2026-12-01-handoff-history.md`). The 2026-10-18 table stays while its L1, L5 and L11 T6
    rows are open; moving its closed rows is a later docs batch, on Quinn's word.
  - **Production:** read 2026-11-21 and again 2026-11-30 (read-only, on Quinn's word): 42 of 42 migrations present,
    2 accounts, both Quinn's. `billing-checkout`, `stripe-webhook`, `billing-jobs` and `account` were deployed
    2026-11-30 (05:52 UTC on 2026-12-01) from `de2c354d`; the lane added no migration.
- **Versions from here (Quinn, 2026-11-21; it replaces the note of 2026-11-20):** twenty-four releases, v0.4.1 to
  v0.4.23, then **v0.5.0**, the fully usable product with the new sell-first onboarding; **v0.6.0** is Ask. Their order
  is the roadmap, `docs/plans/2026-11-21-v04x-to-v050-roadmap.md` (draft r3; merged to main on Quinn's word
  2026-11-30, PR #86). The merge signs nothing: the roadmap's amendment drafts stay unsigned and its list of open
  decisions stays Quinn's. v0.4.2 opens with the three items under "First in v0.4.2" above, ahead of the roadmap's
  own v0.4.2 contents.
- **Ruled, not yet signed (Quinn, 2026-11-30: nothing in `VISION.md` or `CLAUDE.md` changes in v0.4.1):** three places
  where the site or the roadmap differs from the signed text are ruled in the roadmap and wait for Quinn's signature on its amendment
  drafts (its 5.6 and 7.4). **The Mac** (ruling 19): the site says "Windows and Mac", `VISION.md` and `CLAUDE.md` say
  Windows; draft A, signed before v0.4.3. Changed 2026-12-02: draft A is signed in the pre-pilot pass, and v0.4.3's Mac rider no longer waits for it (the "Parked until one pass" bullet above). **Sales** (ruling 16): buying opens with v0.5.0 and the official launch
  stays fall 2027; draft B, signed before v0.4.22. **"Free forever"** (rulings 23, 41 and 42): a grant to the pilot's
  students written into the terms, not a tier, and the site's line comes down on January 11 or when the pilot's
  places are taken, whichever is first; draft B, its grant part before the first pilot student. Until a draft is
  signed the signed text stands, and the app is Windows-only.
- **Small items for a point release: all closed in v0.4.2 (merged, untagged).** #100 closed the view transition's unhandled `t.ready` rejection (S-01, H-12),
  Lock in's hash staying on the finished task after Start next (S-03, H-14), `drawClock` rebuilding `#clock` on every poll (S-04, H-15) and the Calendar's untested
  day rollover (S-05, tests only: the rollover already worked); #99 closed the Done tab showing `closed_this_week` verbatim, with approval cards counted as tasks and a
  re-opened task still listed (S-02, H-13, F-19). (The Wizard's plan buttons now render the server's offer, T4 of the v0.4.1 lane.)
- **The privacy page and the pilot form (Contract, Quinn's):** knowlu.com's pilot form posts to Google Forms
  (`site/index.html`), and `site/privacy.html` (version 2026-11-21, line 110) now names it: "your answers go to a
  Google Form". The site's "Windows and Mac" is Quinn's choice for the pilot, 2026-11-19; the app itself is
  Windows-only.
- **The legal pages rewrite** (`docs/specs/2026-11-17-legal-pages-rewrite.md`, the audit in
  `docs/reports/2026-11-17-legal-pages-audit.md`, and `docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md`)
  is on `main` since PR #90: `site/terms.html`, `site/privacy.html` and `site/pilot-privacy.html`, terms
  and privacy at version 2026-11-21 (the pilot statement carries none), with `TOS_VERSION` and `PRIVACY_VERSION` at `2026-11-21` (`app/src/account.rs:24-25`). Whether
  knowlu.com serves them is unverified from here.
- **Quinn's other rulings of 2026-11-17:**
  - Grades are shown as text (VISION amended).
  - The company is KNOWLU LLC, under Kentucky law and Kentucky courts.
  - Liability is capped at what the student paid in the prior 12 months.

*Moved 2026-12-01 to `docs/reports/2026-12-01-handoff-history.md` (its first heading): the C-series record of §1.*

## 2. What gets built, and how it is kept apart

**The lanes, 2026-09-30 (from the ledgers, after the Gmail merge):** Gmail connect MERGED (#26, `199cd1f`; T12 staging deploy done, T13 live proof is Quinn's). M2 editing MERGED (#27, `30b6fb7`; T10 live proof is Quinn's). Events lane: building, plan on branch `events`. Email forwarding to Knowlu: spec signed 2026-09-30, amendments and plan on main (branch `email-forwarding`); staging receiver (SES, us-east-2) being set up. **2026-10-03: INTEGRATED on `email-forwarding` at `156ee3e` (T17: the engine, app and cloud sub-branches and `main` `43d4b1b` merged, one `ci.yml` step), not merged to `main`; the reference docs (T13b) are written; Checkpoint D and T18 wait on Quinn (item 2a, Open).** Docs-only PRs now report the required checks (#28). B1 closed (event-4 did not ship). The 2026-09-29 table that followed is in `docs/reports/2026-12-01-handoff-history.md`.

**The lanes now: session 5, the friends-MVP push (2026-10-18).** Quinn's goal: an MVP friends can test for
free, with prod parity and an unsigned CI release that installs and updates. The plan, rulings, Quinn's
block and conflict rules are in `.superpowers/handoffs/2026-10-18-START-HERE-session-5-mvp.md` (§1, §5);
each lane keeps a ledger at `.superpowers/sdd/2026-10-18-<lane>/progress.md`. A lane PR merges on green CI
plus `reviewer` (`contract-reviewer` for the contract list); the email-branch merge, tags, prod deploys and
secrets, money and rule changes still ask Quinn. `main` is `904c902` (2026-10-19: PRs #39, the
ingest time-bomb fix; #40, L2's grades score; #41, the session-5 specs, plans and reviews). The
`email-forwarding` branch is 262 commits ahead of it and 23 behind it (`git rev-list --count`, 2026-10-20),
so the merge is not a fast-forward: L0 merges `main` into the branch first. `git merge-tree` shows one
conflict, `engine/src/coursework.rs`, where both sides pinned the same time bomb (the branch's `0c8230e` and
main's #39); it is off the contract list, so `integrator` resolves it, keeping one pin per test.
`origin/email-forwarding` is stale at `b3df445` (2026-10-01), so the 262 are unpushed (HEAD `2c76305`).
**The proof-only hunks are reverted** (2026-10-20, by file name: `app/src/{main.rs,debug_port.rs,mail.rs,
mail/backfill.rs,mail/live.rs,mail/runner.rs}`). They are kept as a patch in the session's scratchpad, never
in the repo, and are re-applied only to build a proof binary, then reverted again. With them applied, two app
tests are red by design: `mail_debug_port::the_hook_is_debug_only_and_reads_one_variable` and
`mail_window::the_popup_is_filtered_opens_nothing_and_closes_its_window`. Never `git add` those files while a
proof is running. Last workspace runs: 2801 passed / 2 failed / 4 ignored at `1c15e8d` with the hunks (the two
above); the clean-tree run at `2c76305` is recorded in the session-5 ledger.
`main`'s CI is green since #39. No lane PR merges over a red check without Quinn's word. The branch stays the
base every lane below waits for.

**The two signed edits of 2026-10-16 (the record of their signature):** Quinn signed Amendments 2026-10-16 (the 6-month price) and 2026-10-16b (the pilot does not pay; the quiet-release gate) on 2026-10-16, in a seed grant session. Their text in `docs/specs/2026-09-09-knowlu-cloud-design.md` and their two `VISION.md` markers (the price line; the pilot paragraph's quiet-release sentence) were applied to the repository on 2026-10-20, on branch `docs/cloud-amendments-1016-1018`. The L8 spec names both amendments as its authority. Their authority lines cite this paragraph, because the funding note that holds the rulings is private.

**Files this section cites that were not committed (2026-10-18 check, `git cat-file -e 0930c67:<path>`).** Untracked:
`docs/notes/2026-10-16-grades-score-not-captured.md`, `docs/specs/2026-10-06-first-day-event-allowance-design.md`,
`docs/specs/2026-10-05-syllabus-class-times-design.md`,
`docs/specs/2026-10-18-friends-testers-design.md`, `docs/plans/2026-10-18-first-day-allowance-plan.md` (L3's plan, T1-T6),
`docs/plans/2026-10-18-p3-registrar-close-out-plan.md` (PR #19's close-out: it merges before L5, see L5a) and the whole of `docs/design/`
(the session-5 handoff §2 names it) exist only untracked in the main checkout (`git status --short` there; none of the seven
(six files and `docs/design/`) passes `git cat-file -e 0930c67:<path>`; this list is the 2026-10-18 state, so re-run `git status --short` in the main
checkout before committing rather than trust it as complete);
`docs/specs/2026-10-10-m365-backfill-redesign.md` and `docs/plans/2026-10-18-c3-m365-backfill-plan.md` only
untracked in the `email-forwarding` worktree. **The controller commits all of them before any lane branches**
(with this file, on the branch that merges first), or a lane's planner cannot find its governing document.
`docs/notes/2026-09-29-funding-and-seed-grant.md` is untracked as well and stays untracked: it is a private note, kept off the
repository because it holds personal details (Amendments 2026-10-16 and 2026-10-16b cite it that way). Never `git add` it.
`.superpowers/` (the session plan, the ledgers) is git-ignored (`.gitignore` line 11) and local to this machine.

| Lane | What | Stage | Agents |
|---|---|---|---|
| L0 Email close-out | **reviewed and passed (2026-10-18, session-5 ledger): `cdeff72`, `4123749`, `68301ec`, none on the contract list; do not dispatch that review again.** Still to review: `ceae879` (the T18c Gmail script fixes and the `thread.js` account-chip parse, which decides whether a thread is the student's own) and `0c8230e` (the coursework pin that closed the review's one Important), so no PR before the reviewer passes both; revert the two uncommitted proof hooks (`app/src/main.rs`, `app/src/debug_port.rs`, see above) after the T18c proof and before the PR; commit the email spec's line-399 fix (the stamp-rule wording) and the redesign note; merge `main` into the branch first (15 behind); T18b pin check, Gmail G1-G3, T18c cleanup; PR, Quinn's go, merge | MVP | controller, reviewer; contract-reviewer if `account.rs`/`approvals.rs` appear |
| L1 C3 M365 backfill | build plan from `docs/specs/2026-10-10-m365-backfill-redesign.md` (signed by Quinn's delegated go, 2026-10-20 (session-5 ledger); all decisions ruled; plan `docs/plans/2026-10-18-c3-m365-backfill-plan.md`), then build; stays guided (D13) if it slips | MVP | planner, reviewer (plan mode), cloud-engineer (the migration and the `mail` function route), contract-engineer + contract-reviewer for `app/assets/mail` `init.js`, test-writer (plan R3a), implementer, console-ui (R11 last) |
| L2 Grades fix | `displayGrade.score` not captured (`docs/notes/2026-10-16-grades-score-not-captured.md`); its inline `json!` v2 regression test goes in `app/tests/grades.rs`, which L4 also edits (`PRIVACY_BUMP_1`), so L2 lands first and L4 branches after it (or L2's test goes in a new file) | MVP | debugger (root cause), test-writer (the failing test first), implementer, reviewer |
| L3 First-day allowance | `docs/specs/2026-10-06-first-day-event-allowance-design.md` (header signed by Quinn, 2026-10-19, session-5 ledger); migration after email's | MVP | planner, cloud-engineer, implementer |
| L4 Honest page + re-consent | `site/privacy.html` to today's app (the interim bump, no lawyer read), `PRIVACY_VERSION` bump, re-consent screen. **This interim bump is the "privacy bump #1" that every gate before the Pilot names** (Quinn's email-ledger rows of 2026-10-18 put bump #1 in wave 1, then took the lawyer read out of it): §3's Release gate and `scripts/ci/privacy-guard.ps1`, the M2 and Gmail specs' conditions, and `PRIVACY_BUMP_1` in `app/tests/grades.rs`, which L4 sets to its version. So its page carries every signed sentence this file owes bump #1, not only the session-5 list (mail, grades, syllabus): the email spec's seven §7 drafts (under "Where these sentences go (D18)", the kept sign-ins paragraph among them; T13a never copied them here; their mailbox-actions sentence is true of Gmail only until L1, because Microsoft 365's older mail is the guided step, D13); M1's grades spec §11 sentences and their pins (§3's MVP lane 1, "What privacy bump #1 owes from M1"); M2's interests sentence and the Gmail connect sentences, with the Gmail spec §8.5's four page tests (both in §4's Pilot row "Privacy bump #1: the lawyer read"); the registrar sentence (L5a); and the testers spec's Q7 sentences if Quinn signs Q7 by L4's page reading (L8). **Not L4's:** the Gmail sender line, which comes with the sender (§3's Pilot). **L4's only if their lane merged first, otherwise that lane's own PR:** L5's syllabus sentence, which L5's amended spec drafts (Q10); and the Microsoft 365 upload row (the M365 redesign's decision 18, signed 2026-10-13: its own row in the email spec §7 table, with §4.9's mailbox-actions sentence), which the C3 plan's R12b puts on the page after L4 (its Q3, open for Quinn, decides whether that edit moves `PRIVACY_VERSION`). Neither L1's upload nor L5's read reaches a release before its sentence is on the page. `privacy-guard.ps1` reads only the version, never the text, so these sentences are held by L4's pins in `engine/tests/site.rs` and by the page reviewer checking them against this list. Owns `account.rs`, **on the contract list**; also sign-out clearing `pending_setups` (the email hand-back) and `app/tests/grades.rs`. **Built 2026-10-20 on `l4/honest-page` (bump #1 commit `d4ee7ab`, `PRIVACY_VERSION` and `PRIVACY_BUMP_1` = `2026-10-20`, PR pending at T17; the privacy guard passes on that tree); the lawyer-read bump is still owed before the Pilot.** | MVP | contract-engineer (edits `account.rs`), contract-reviewer, console-ui, reviewer for the page text; Quinn reads the page |
| L5a UA registrar close-out (PR #19, `p3-registrar`) | **Quinn ruled 2026-10-18: #19 merges BEFORE L5** (against the recommendation to rebase behind L5). Plan `docs/plans/2026-10-18-p3-registrar-close-out-plan.md`, tasks B1-B9 (B1 merges `main` into the branch **after the email merge**: a merge, not a rebase; B9 is the live proof at the machine, B9a the registered status codes). R0 spike **done** (2026-10-18; the rows call is `registrationHistory/reset?term`, per-meeting dates on every row, not paged), so it is not asked again. Rulings: matched rows confirmed hard as the student (R24); a hand-set field the registrar changes gets the existing `commitment-check` card (no `AMENDABLE_FIELDS` change); G2-G5 confirmed; the per-source table in `commitments.rs` is built now (B3) and L5 adds a syllabus row; the registrar's privacy sentence rides L4's page ("at schools Knowlu supports"); the CLAUDE.md sentence is added as written, in #19's merge. **The friends release carries the registrar button only if B9's live proof passes before L10's tag and L4's page has the sentence;** otherwise the UA row ships without its registrar entry. Review of `2ad1e3d` (A1) FAILED with two important findings (`withdraw_stale` misses the registrar hold; the registrar writes as the CLI default `quinn`, not the vault token), now phase B tasks. **Files it touches that other lanes own** (`git diff --name-only 0930c67...p3-registrar`): `app/src/main.rs` (L6's: #19 merges first, L6 rebases its `main.rs` edit over it), `app/static/console.js` (a queue slot, B5), `CLAUDE.md` (the sentence), `site/privacy.html` (no edit; the sentence goes through L4), and **`engine/tests/fixtures/registrar/banner-ua-registration.json`, which is on the contract list (`engine/tests/fixtures/**`): contract-engineer edits it, contract-reviewer reviews that diff, never `reviewer` or `implementer`** | MVP, before L5 | controller, planner (plan done), reviewer, contract-engineer + contract-reviewer (the fixture), implementer, mechanical (B9a), console-ui (B5) |
| L5 Syllabus read (was class times) | `docs/specs/2026-10-05-syllabus-class-times-design.md` (**signed by Quinn, 2026-10-19: revision 2, its amendment included** (the spec's status line); **S2 spike done 2026-10-18; Quinn ruled Q10: build the Simple Syllabus read (Offer A) and widen it beyond class times** (grade information, late-work policies, test and quiz dates, assignments), with #19's E1-E10 in the amended spec; its plan starts after L5a merges). The S2 facts: the structured section attributes carry no meeting time, day or room; clock times are free text in 2 of 8 documents; the plain GET outside the page is refused (403), so the read runs in the page. Owns `approvals.rs`, **on the contract list**; also touches `surface.rs` after L7; adds one row to L5a's per-source table | MVP, may slip | planner, contract-engineer (edits `approvals.rs`), contract-reviewer, implementer, cloud-engineer, console-ui |
| L6 Runtime removal | ruling 10; owns `app/src/main.rs` and `commands.rs` (other lanes hand it their Tauri-command registration lines). Deleting `engine/src/runtime.rs` deletes one of CLAUDE.md's four `#[ignore]`d tests (the real-runtime smoke test), by deletion with the module and never by un-ignoring, so the "four tests" line in CLAUDE.md becomes three; **that CLAUDE.md edit is a rule change and goes to Quinn, not into the lane PR** *(done: `CLAUDE.md` now says three, checked 2026-11-27)* | MVP | planner (small plan), implementer, reviewer |
| L7 Named issues | OpenRouter 402, Gmail "source went quiet"; `surface.rs` before L5. **Built** on `l7-named-issues` (cloud, engine, read model, and the console page T5, built on L4's branch), PR pending at T8; `surface.rs` is free for L5 after T8 | MVP | implementer, console-ui |
| L8 Testers | comp entitlement for a named list, per-tester usage and cost view on prod (`docs/specs/2026-10-18-friends-testers-design.md`, signed by Quinn 2026-10-19; its Amendment 2026-10-20 signed by Quinn's Q1, Q7 and §8.3 rulings) | MVP | planner, cloud-engineer |
| L9 Prod parity | §4's checklist, with email's migrations and functions, after the key roll (§4); steps (1)-(2) are re-run after each later lane that adds a migration or function change merges, in merge-stamp order (L3, L8, L5, L1: L3's migration and judge-function redeploys, L8's `<stamp>_testers.sql` and the billing-checkout and entitlement redeploys, before any comp account exists on prod; L11's `20261020000400_mail_follow_ups.sql` and the redeploys of `mail-inbound`, `gmail-read`, `mail-process` and `mail`, its stamp recounted at its T9 under M5); steps (1)-(2) first, then L10's first tag publishes the privacy page (step (3)), then step (4)'s secrets; Quinn's go per prod deploy | MVP | cloud-engineer; the controller runs every prod push |
| L10 Release for friends | unsigned CI release v0.1.x (the first tag also publishes `site/`, so it sits between L9's steps (2) and (4)), install and updater proof, a one-page install note; Quinn's go per tag | MVP | integrator, docs-keeper |
| L11 Email cloud follow-ups | plan `docs/plans/2026-10-20-email-cloud-follow-ups-plan.md` (FINAL, Quinn's rulings Q1-Q5 of 2026-10-20), branch `email-cloud-follow-ups`: `mail-process` entitlement gate and the lapsed hold (T3), Rotate's `rotated_from` and D22 (T4), one count per SES receipt (T5), migration `20261020000400_mail_follow_ups.sql` (T2), spec markers (T7). **Owed: T6** (an out-of-credit answer spends no attempt, one-hour hold, instance pause), held until L7's cloud half is on `main` (C3), then its own small PR on `email-cloud-follow-ups-credit` from `main`; its spec marker (§4.7 step 5) goes with it. **Owed:** unlapse writes `pending` inside an open Rotate grace (plan §9). L9 redeploys `mail-inbound`, `gmail-read`, `mail-process`, `mail` | MVP | cloud-engineer, docs-keeper, reviewer |
| O1 Turned-in work | spec `docs/specs/2026-10-23-onboarding-redesign-draft.md` §6 (Quinn's Q3, Q11 and Q-A, 2026-10-23); plan `docs/plans/2026-10-23-o1-turned-in-work-plan.md`; branch `feat/o1-turned-in-work`. **Built, T0-T8 (review T9 and live proof T10 pending, not pushed):** work the source says is turned in is never a task. zyBooks and VHL at 100% and Blackboard items the gradebook shows submitted (`needs-grading`, `exempt`, or `graded` with a score above 0; a graded zero or no score stays live) are archived as `imported-done` at first sight for zyBooks and VHL (a source group new to the vault) but, for Blackboard, only on the vault's first ingest (`state/today.md` absent); a feed added later, or a first slot whose grades capture was skipped, gives live tasks that are marked done afterwards with Undo. Otherwise they are marked done afterwards (`completion::apply_done`, `agent:knowlu.completion`, through `write`) and listed on "Closed this week" with an Undo button (`Closed.undo`). A pending or rejected "Mark done" card of any origin (mail included) blocks the apply, by design; mail keeps its cards. The slot is now `sync → coursework → grades → ingest → judge → rank`. **Expected upgrade flood:** on an existing vault, the first slot after this ships marks every already-submitted Blackboard task (grades connected) and every 100% zyBooks or VHL task done at once, each with an Undo row on "Closed this week" for seven days; tasks with a pending or rejected "Mark done" card are left alone. This is Q3 working, not a fault; T10 step 5 counts it. T10 note: the first slot after onboarding must capture grades, or Blackboard's submitted items arrive live and are marked done only by the next slot. The `CLAUDE.md` slot line is the controller's edit in the same PR. | MVP | test-writer, implementer, console-ui, docs-keeper, reviewer |
| E1 Evening ranking (its 20:00 step is replaced by D1 below) | spec `docs/specs/2026-10-23-evening-ranking-rule-draft.md` (ruled by Quinn, 2026-10-24); plan `docs/plans/2026-10-24-evening-ranking-plan.md`; branches `feat/evening-ranking` (code) and `docs/evening-ranking` (docs). **Built; review next; unpushed.** From 20:00 vault time, tasks due later tonight rank first: `ranking::rank_at` (`c3d18a6`), `rank --now` (`501d08b`), the live page ranks at its own `now` (`123ee02`); `state/today.md` keeps the daytime order unless a slot runs after 20:00. Reviews (T6) and the scratch demo (T7) are next, `contract-reviewer` for `engine/tests/evening_rank.rs` (Q-2). Q-1 is moot: D1's consecutive runs decide the `Due today` order. **Follow-ups:** Q-3's zone split (`rank` takes the day in the machine's zone but the moment in the vault's; take the day from `vault_zone`, as `surface` does); aligning `surface --now`'s looser parse with `rank --now`'s strict one; O6's hook moved to D1 (`closes_tonight` is deleted). | MVP (UI) | test-writer, implementer, reviewer, contract-reviewer, docs-keeper |
| D1 Deadline ordering | spec `docs/specs/2026-10-24-deadline-ordering-formula.md` (Quinn's Q5, 2026-10-24); plan `docs/plans/2026-10-24-deadline-ordering-plan.md`; branch `feat/deadline-ordering`. **Built through T5, docs done (T6), scratch demo done (T7); final review's fix round next; unpushed.** Replaces E1's 20:00 step with a formula: the usual order unless it would cost a deadline, then deadline order, `W` (won't fit) last, overdue work first while it costs nothing (`ranking::plan_at`); the page shows consecutive runs, moment-based labels, `fit_text`/`fit_why` and the meter's `give_text`. **Follow-ups:** O6's hook (`ranking.rs`'s `deadline` function, where a late window's close goes; it replaces the deleted `closes_tonight`); the two `weekcal.rs` gaps (spec §12: an overnight commitment, and `free_blocks` with an inverted class); weighting by grade share. | MVP (UI) | test-writer, implementer, reviewer, contract-reviewer, docs-keeper |
| R1 RLS suite | plan `docs/plans/2026-11-09-rls-pgtap-plan.md`; **MERGED 2026-11-10** (PR #73, `3c48bde6`). A pgTAP suite in `cloud/supabase/tests/` (matrix, `anon`, own rows, service-only tables, functions, platform schemas, and a self-test that plants each check's fault), run by the `cloud-rls` job (858 tests at the merge; 870 since S1 below). No hole found. Its README section is "The row-level security suite" in `cloud/supabase/README.md`; no migration | Hardening | cloud-engineer, docs-keeper, reviewer |
| S1 Security leftovers | plan `docs/plans/2026-11-11-security-leftovers-plan.md`; branch `security/leftovers`. `cloud-rls` runs the Security Advisor's security lints after pgTAP and fails on a warning; migration `20261111000100_client_table_rights.sql` (client roles lose TRUNCATE, REFERENCES, TRIGGER and MAINTAIN on `public` relations and in `postgres`'s table defaults, and EXECUTE on the two sync trigger functions) is **applied on staging and production 2026-11-11 (production 15:11Z, on Quinn's go)**, with a live staging sync push and tombstone through `sync-push` after it; pgTAP C10, C11 and a trigger-inclusive F2; a stricter static definer guard; cargo forces `NO_PROXY` for loopback tests. Production's advisor was read for the first time (security note) | Hardening | cloud-engineer, docs-keeper, reviewer |
| S2 Judgment input fixes | PR #76 (`9f133280`): typed fields reach judgment prompts only in the shape the device sends, deployed to both projects 2026-11-11 (production 00:31–00:34Z). PR #78 (`0926f0c1`): an email Date header with a trailing comment such as `(UTC)` still anchors a relative due, and the module's date patterns run in linear time; staging 01:16–01:17Z, production 04:08–04:09Z, all 16 functions that bundle `_shared/judge_due.ts` | Hardening | cloud-engineer, reviewer |

Serialisation: `console.js` is one queue (L4, L7, L1 R11, L5a's B5, L5); migrations stamp in merge order (email, L3, L8,
L5, L1; L5a adds none; L11's stamp is `20261020000400`, rechecked at its T9); L5a (#19) merges after the email merge and before L5, and before L6 makes its `main.rs` commit (if L6 is ready first, L6 merges first and L5a's B1 re-applies #19's `main.rs` part, recounting by script); `main.rs` and `commands.rs` are L6's; `account.rs` is L4's and `approvals.rs` is L5's (both on
CLAUDE.md's contract list: contract-engineer edits, contract-reviewer reviews, never `implementer`); `surface.rs`
goes L7 then L5; `app/tests/grades.rs` is L2's first (the `displayGrade.score` test), then L4's
(`PRIVACY_BUMP_1`), though both are wave 1. Every spec a session-5 lane builds against is signed: the syllabus spec and the allowance header (block item 5), the friends-testers spec (Quinn, 2026-10-19) and the M365 redesign (Quinn's delegated go, 2026-10-20); §4's row "Sign the C3 and L8 specs" is closed.

*Moved 2026-12-01 to `docs/reports/2026-12-01-handoff-history.md` (its second heading): the lane table of 2026-09-29, the counts, and the C-series and J streams table of §2.*

## 3. Sequence: the stages

**▶ RESUME HERE (2026-09-29; for 2026-12-02 on, start at §1's first block: what is being built, what is parked until one pass before the pilot, and why nothing waits on accounts, the terms, privacy wording or a tag).** Work moves in stages named for what the student gets, signed by Quinn
on 2026-09-29 (the cloud design's Amendment 2026-09-29, ruling 10): **MVP → Pilot → Launch → Beyond**,
entered through **Integrate**, this session's one-time entry gate (not one of ruling 10's stages).
**This section is the single ordering.** `VISION.md`'s "Build order" states the stages and
`docs/notes/2026-09-29-vision-program.md` maps the MVP's gaps and the phases after it; where either
names an older order, this section wins. The C-series is closed at C3′ and stays as history (the last
subsection); no C-number is issued again and none is renumbered.

Where it stands: **Integrate is done except three items** (below), and the **MVP** comes next,
starting with M1 grades. The controller's running state for the current session is
`.superpowers/sdd/2026-09-29-ultracode/run.md` (local, git-ignored); the lanes are in §2.
The dev app is Quinn's live staging profile (`Test`), left as it is until cut day.

| Stage | The student gets | Exit (all must hold) |
|---|---|---|
| **Integrate** | Nothing new: one trunk that every later build comes from. | #17, #11, #12, #14, #16 and #18 merged with CI green on `main` and 0 other warnings; the Credential Manager flake fixed; ruling 11's human token in place; staging's applied migrations equal the repo's list and the staging smokes pass; Amendment 2026-09-29 signed; §3–§4 in stages. |
| **MVP** | Everything the founder's quinn-ops did, plus grades from Blackboard, proven on a founder-owned scratch profile and test account on staging, with no second person. | The parity audit re-run shows no open row; the founder's grades proof has passed through the app's real gate on a dev build of `main` (the policy-read gate is suspended until 20 paying users: Amendment 2026-09-30, A13; no read or date is needed); Quinn says "MVP reached". |
| **Pilot** | A few undergraduates other than the founder, on the released app, one computer each, needing nothing from anyone. | Everything under "Pilot" below has shipped, and the measure Quinn sets at entry is met (proposed by the controller; ruling 10 names no exit, an open question below). |
| **Launch** | Any US undergraduate can pay $12.99 every 4 weeks (or $84.37 a year) and use Knowlu on more than one desktop. | Everything under "Launch" below is done (proposed by the controller; ruling 10 names no Launch exit, an open question below). |
| **Beyond** | Each VISION phase that makes the morning answer better. | No stage-wide gate. Per feature: a signed spec, a plan, a review, a merge and a live proof. |

A stage's exit holds before the next stage begins (ruling 10).

### Integrate: done except one check (items 1-3 closed; the refund-migration row in §4 is still open)

**Done 2026-09-29.** Merged green, in this order: #17 (`fix-literal-dashes`), #11 (stream J, T0–T9),
#12 (J's follow-ups), #14 and #16 (the commitment model's phases 1–2, with P21's sync of
`commitments/`), then #18 (the vision, the agent roster, the settings, the signed Amendment 2026-09-29
and the VISION fixes). `main` is `86a3431`. Required checks on `main` since the same day: `test`,
`cloud`, `eval-gate` (strict off; admins not enforced, so a docs-only direct push still works; never
merge with `--admin`). `p3-registrar` and `two-desktop` are open as draft PRs #19 and #20, as a record
only. `m1-grades` is pushed with no PR.

**Merged 2026-10-01 (facts from `git log origin/main` and the ultracode run ledger):** #28 (the docs-only
CI fix: docs go by PR again), #29 (the grades policy-read gate suspended until 20 paying users, A13), #30
(docs) and #31 (events, MVP). The MVP lanes now on `main`: Gmail connect, M2 editing, events and grades.
The remaining MVP lane is email forwarding to Knowlu (item 2a below).

**Proven 2026-10-02 (live proofs on a dev build of `main` `376e8ba`, scratch profile, proof account,
staging; facts from the run ledger; each row closed by Quinn's word 2026-10-02):**
- **Gmail connect** (T13): all seven checks passed (no Gmail step in onboarding, Connect, a slot that
  proposed 11 cards, approve, revoke at Google then Reconnect, two-step Disconnect with grants 0, queue
  and seen sets 0, cleanup). Two findings, both fixed in the proof-fixes PR: the
  consent poll stopped before a ~3 minute consent finished (`49debd0`, `b167e73`), and the deck card
  did not show its Gmail attribution, D15 (`0aad6d5`).
- **M2 editing** (T10): all six checks passed (body edit and Undo, conflict refusal with the draft kept,
  preferences, interests, sync carries no `profile/` records, Not shown 34).
- **Events** (T10): passed with recorded gaps. No obligation card appeared in the feed, no carried
  series date existed (every date was card-listed), and no accepted all-day date fell on the proof day;
  the T4, T4c, T4d and T7 tests stand for those. Findings: failed model calls were charged to the
  first-day event allowance (event cap 80 a day, doubled to 160 on an account's first two judging days;
  fixed in the proof-fixes PR, `65c5e43`), and the wizard showed the "Blackboard or Canvas?" chooser
  after a curated pick (F4, fixed in the proof-fixes PR, `f680445`). Root cause of F4: the reviewer was
  right about the mechanism, but the chooser was stale and F4 does fix what the proof saw. On `main`
  `376e8ba` the chooser becomes visible only when an `open_lms_window` call fails (`console.js:3111`, in
  the `!r.ok` branch of the `#wiz-lms-open` handler, call at `:3106`). It ships `hidden`
  (`index.html:148`), `.wiz-row[hidden]` keeps CSS from leaking it (`console.css:445`, `:450`),
  `renderWizard` and `pickSchool` (`:3374-3387`) never touch it, and `lms_link.rs:230-231` answers every
  `ok:false` with a non-empty error. So a curated pick could not show it; what was seen was a chooser
  left over from an earlier failed call that the pick did not hide, and F4 now knows the curated
  campus's LMS in the wizard.
- **Grades** (A13, through the suspended gate): connect, capture, refresh (2 courses, 12 changed items),
  silent refresh and forget passed. Not run: an uncurated school's "not available" check (it needs a
  second onboarding). A scheduled slot's capture was not observed (run-slot-once cannot reach the kept
  session), and two courses answered 403.

**Left, as written 2026-09-29** (each merge or deploy on Quinn's word at the time, asked in one line with the
evidence). **Status 2026-10-18 (from `git log origin/main`): items 1 and 2 are MERGED** (#21 `97dc27b`,
#23 `6bea8af`); item 3's staging gate passed 2026-09-30 (the C3′ record, `docs/reports/2026-12-01-handoff-history.md`). Nothing of Integrate is left except §4's
refund-migration check, which no ledger row records as done (below); the entries stay as the record.
1. **The Credential Manager flake — MERGED #21 (`97dc27b`)** (worktree `fix-credman-flake`). `app/src/account.rs`'s
   `PENDING_TARGET` (`knowlu/pending/session`) is machine-global, so two processes running the app's
   tests collide on it. The fix belongs in the test helpers or a per-process target override; a change
   to `account.rs` is contract-list work (contract-engineer, then contract-reviewer). Until it merges,
   only one lane runs `cargo test -p knowlu` at a time.
2. **Ruling 11's human token — MERGED #23 (`6bea8af`)** (worktree `human-actor`). Every vault the app creates writes the human
   actor `student` (`journal::HUMAN_ACTOR`), recorded once in `config/actor.yaml`; `quinn` reads as the
   same human actor forever; a test fails on the bare literal `"quinn"` in non-test code outside the two
   constants. Existing vaults and every frozen reference stay byte-identical. Contract-list work:
   contract-engineer at xhigh, reviewed by contract-reviewer. It is also one of the Pilot's gates.
3. **Staging matches the repo — gate passed 2026-09-30.** The controller runs the staging runbook (cloud-engineer's, in this
   wave) and the smokes by OTP session. Its order comes from `docs/notes/2026-09-22-stream-j-rollout.md`,
   read first: `20260922120200` before `gmail-read` is deployed; `20260922120100` and `120200`, then
   `judge-task`, `judge-event`, `judge-email` and `gmail-read` redeployed together, straight away; the
   telemetry handler (#12's F7) before any engine that carries F8; then `20260926000100`. One
   `db push --include-all`, because J's migrations sort before `20260923000100`. Production waits for
   the Pilot (§4).

This rewrite of §3–§4 is Integrate's last docs item; docs-keeper then updates §2's lane table.

### MVP: next

**For the student:** everything the founder's quinn-ops did, plus grades from Blackboard (VISION,
"Build order"; Amendment 2026-09-29, item 9). Since session 5 (2026-10-18) the MVP is the app **given to friends to test for free**: their
non-founder accounts get a comp entitlement (L8), on prod parity (L9) and an unsigned CI release that
installs and updates (L10), so L8-L10 are MVP work, not Pilot work. Quinn's 2026-10-18 ruling (session 5, §1.2, the MVP scope extras) also moved four items out of ruling 10's Pilot list into the MVP: runtime removal (L6), the 402 and "source went quiet" issues (L7), the re-consent screen (L4) and production parity (L9). **Signed in the cloud design's Amendment 2026-10-18** (by Quinn's delegated go, 2026-10-20, session-5 ledger), which also records the UA registrar (L5a) as built in the MVP and leaves open whether the MVP's exit gains the friends' finish line. **The syllabus read (L5) is a wave-1 MVP lane**, built now on `main` but not an exit condition of the friends' release (syllabus spec Q19, signed by Quinn 2026-10-19); cloud ruling 5 and `VISION.md`'s Syllabi, onboarding, Beyond and open-decision lines carry the spec's §0 amendment (L5 T0, applied by Quinn's delegated go, 2026-10-20). The lane table in §2 is current; this
list is the 2026-09-30 record, and §3's Pilot list and §4 below keep those four items only as history. Through 2026-10-02 it was proven only on a founder-owned scratch profile
and test account on staging. It holds the commitment model's phases 1–2, merged in Integrate (their
phase-1 follow-ups, the split card and hand-set `meets`, go in an MVP schedule lane), and these lanes,
in this order (gap ids from the vision program note; **status 2026-10-18: M1 #25, Gmail #26, M2 #27 and Events #31 are merged and the email branch is integrated, so "Next: main merged into the branch" below is done; do not re-run M1's merge steps**):

1. **M1 grades** (P2; branch `m1-grades`; spec `docs/specs/2026-09-29-grades-design.md` and its plan,
   on that branch). Task 1 is built and reviewed (its fixes at `29f1542`). Next: `main` merged into the
   branch (textual conflicts in `ids.rs`, `backup.rs`, `sync_contract.rs` and `sync_rows*.ts`, plus two
   semantic updates no conflict shows: `migrations_sync_test.ts`'s newest-migration assertion and the
   backup-folder count test), the grades spec's signed edits 3–5, Tasks 2–8, then Task 9's whole-branch
   review at xhigh. **Merge** on that review, green CI and Quinn's word; then `20260929000100` goes to
   staging (applied 2026-09-30). Ruling 12's gate is suspended until 20 paying users (A13). The one predicate in
   `app/src/grades.rs` still gates Connect, refresh and the slot, and while `POLICY_READ_GATE` is
   `Suspended` it admits every curated Blackboard row, dated or not. The date-and-bump test still keeps
   any date off `main` until privacy bump #1; M1 drafts its privacy sentences in the grades spec's §11, never in
   `site/privacy.html`, and never moves `PRIVACY_VERSION`. Grades keep `ids::derived_id`
   (path-deterministic, so every desktop derives the same id); two-desktop may move them onto its
   `import_id` when it resumes. **The founder's live proof** follows the merge, with Quinn at the
   machine in the Blackboard sign-in window (the proof harness cannot drive it), on a dev build of
   `main` that waits on no policy read (A13: the gate is suspended); then the scratch profile
   is cleaned up. **What privacy bump #1 owes from M1** (the branch touches none of it): spec §11's two
   sentences on `site/privacy.html`, its Effective date, `PRIVACY_VERSION`, the sentence pins,
   `PRIVACY_BUMP_1` in `app/tests/grades.rs` set to that version, and the lawyer-packet delta; the
   re-consent screen (R-PS-4) was built by L4 (2026-10-20, `d4ee7ab`; bump #1 is version 2026-10-20, so `PRIVACY_BUMP_1` is set and the owed sentences are on the page). No `policy_read` date is
   recorded while A13's suspension holds. `20260929000100` is applied to staging before any
   release that writes `grades/`.
2. **Gmail connect in the app** (P3, taken out of C4): the settings row's Connect and Disconnect (H9
   phase (b); `set_google_calendar` does not exist yet, so the command and its row are written
   together) and the Gmail step's incremental-consent button and copy. Research first (sized M; it
   checks what C2's `google-connect` and `gmail-read` and the wizard's phase (a) already cover) → spec
   → Quinn signs → plan → build → merge. Gmail stays in Google's Testing mode until `gmail.readonly`
   verification (Launch): 100 test users, refresh tokens that die after seven days.
   **MERGED 2026-09-30 (#26, `199cd1f`); T12 staging deploy done, T13 the founder's live proof is Quinn's.** Earlier state (2026-09-30):
   spec signed 2026-09-29 (`docs/specs/2026-09-29-gmail-connect-design.md`) and
   plan (`docs/plans/2026-09-29-gmail-connect-plan.md`); built on branch `gmail-connect`, not merged:
   the cloud lane (`gmail-read`, `google-connect`, migration `20260929000200_gmail_disconnect_purge.sql`),
   the app commands `google_status`, `google_connect` and `google_disconnect` (console list 54 on `main`,
   73 distinct), the engine's D4 gate and D7 task-to-card routing,
   and the page (Settings row, two-step Disconnect, wizard Connect Gmail button). Waiting: the transport
   stop (T8, on PQ1's answer), the staging deploy (the controller's), the founder's live proof and the
   whole-branch review; merge needs Quinn's word and the code push is asked. No release is cut from
   this branch before privacy bump #1 (done by L4: version 2026-10-20, commit `d4ee7ab`, PR pending at T17).
2a. **Email: email forwarding to Knowlu** (spec `docs/specs/2026-09-30-email-forwarding-design.md`,
   signed 2026-09-30, amendments A1-A13; plan `docs/plans/2026-09-30-email-forwarding-plan.md`). Built
   in its own worktrees (`email-engine`, `email-app`, `email-cloud`; build started 2026-10-01); the staging
   receiver is in SES us-east-2 and the S0 DMARC gate passed 2026-10-01; no release is cut from a `main` carrying it before privacy bump #1 (D18; `scripts/ci/privacy-guard.ps1` fails such a release, 2026-10-04; bump #1 is done on the L4 branch, version 2026-10-20, commit `d4ee7ab`, PR pending at T17, so the guard passes there).
   **2026-10-03:** the lane is integrated at `156ee3e` (T17; its ledger row holds the gate counts) and its
   reference docs are written (`docs/reference/app.md`'s Email bullet, `engine-commands.md`'s `mail-applied`
   and mail-pass bullets, `cloud/supabase/README.md`'s mail section and AWS runbook). PQ10 is
   ruled (2026-10-04: Blackboard rows built; the model path until the pilot for Canvas, zyBooks and
   due-date-changed; pilot task T3a.3 writes their rows from pilot students' real mail) and Checkpoint B is
   closed at `0aea395`. **Resolved 2026-10-04:** PQ13 (b), due-aware, built (`79c1742`, `c99785f`), so
   Checkpoint D is closed on it; PQ14, an unanswered `mail-resolve` claim held 3 slots then given up with
   the unmatched notice, built (`2adf0c9`); D18, the release-time check, built (`5470cd2`); Q2/G2 signed
   (T15.0's `surface` fields stay); G3 (the pace constants stay provisional, S6 runs in the pilot); G4
   (the deletion-refused copy stays as written). Still open: PQ10's Canvas and zyBooks templates, pending
   Quinn's forwarded sample emails (T3a.3); S6 (`MAX_PER_MINUTE` 10 and `MAX_PER_DAY` 600 in
   `app/src/mail_steps.rs` stay provisional for Microsoft 365, and T18c keeps a school backfill under 600
   until it runs; Gmail's day is Quinn's 2026-10-19 ruling: 1,500 originals in at most 300 messages over a
   rolling 24 hours, and 600 page loads, see the Gmail backfill note below);
   PQ3 (the digest, T16). T14 (UA's mail fields) is not built. T18
   needs Quinn: the sign-ins at the machine (S1-S3) and the merge word (the staging secrets were set
   2026-10-05, T18a).
   **Gmail backfill, as built 2026-10-19 (Quinn's rulings; plan T11.2 "Gmail's caps, as built"):** a day is
   at most 1,500 originals and 600 page loads per UTC day and 300 Gmail messages over a rolling 24 hours,
   kept by instant in `mail.json` `gmail_messages`; a backfill the 300 hold waits until 30 have freed
   (`efb5926`). Microsoft 365 stays at 600 a day. `lone_stall` is a backfill's stall record and
   `recover_stall` a slot's (`a83a2a8`). A lapsed mailbox is reported `covered` by the app after a whole
   pass (`7c917b3`, merged at `1c15e8d`). A Gmail forward whose recipient did not draw is retried once, then
   stops with "the forward's address was not accepted" (`7f33a3a`, `ae3d428`, `32d41de`). **Accepted for the
   MVP:** the backfill's `Routine` is seeded once (`app/src/mail/backfill.rs:484` on the committed tree), so
   slot sends during a 30-free wait can push the rolling count slightly past 300. **Open follow-up (after the
   MVP, Quinn):** one shared Message-ID key between `gmail-read` and the forward path, which closes the
   window where a lapse during setup files a gap twice (spec §4.11 step 3).
3. **M2, body and profile editing** (P5): a body write through `write`, the drawer's body editor, and
   profile editing (interests, preferences). Sized M/L, not small: the engine can only append a body
   line today, so replacing a body is new `write` and journal semantics, and a journal record that
   syncs is a new privacy class. The spec decides the primitive and what the record holds, and
   privacy-reviews it; contract-engineer and contract-reviewer build the primitive at xhigh; the drawer
   editor goes to console-ui. If time is short, Gmail connect goes first.
4. **Events** (P4): required events become tasks; events can be accepted and declined. Spec first
   (sized L); it builds on #12's `unsure` card and the `j-events` branch (the closed T3 experiment, kept
   as this lane's harness).
5. **P6, the small parity items:** a producer for Good to know items, conflict flags, opportunity
   proposals expiring after 14 days, the dropped-event audit list. Sized as a list; Quinn marks each do
   or cut; small "do" items go to `mechanical`.
6. **UA's university-policy read leaves the MVP** (ruling 12, suspended until 20 paying users:
   Amendment 2026-09-30, A13). The grades proof waits on no read. A13's review trigger is the 20th
   paying account (§4).

**The 2026-09-30 session's cut line, superseded by §2's session-5 lanes** (focus report §5): M1 merged is a must; Gmail connect and M2 are should
(Gmail first if time is short); the events spec (signed, not built), P6's sized list and the rewritten
production-parity runbook (§4, run only if Quinn sits for the secrets) are could.
### Pilot

**For the student:** a few undergraduates other than the founder, on the released app, one computer
each, needing nothing from anyone.

**Entry, Quinn's:** the number of students and their universities, the length, and a measure drawn from
VISION's successes 1, 2, 5 and 6. **Whether pilot students pay is ruled: they do not** (about 30 students;
Amendment 2026-10-16b, signed 2026-10-16, `docs/specs/2026-09-09-knowlu-cloud-design.md`). That amendment
also gates any outside paid sign-up (the quiet release from spring 2027): the lawyer reads the terms as
well as the privacy page, Kentucky sales-tax registration, Stripe live, a signed installer (Azure) and
`site/terms.html` carrying the Amendment 2026-11-10 prices as Amendment 2026-11-17 amends them (on `main` since PR #90, version 2026-11-21; whether knowlu.com serves it is unverified); none of that is scheduled until Quinn sets a quiet-release date. **The measure and size are
ruled (Quinn, 2026-10-15; `docs/notes/2026-09-29-funding-and-seed-grant.md` §3c):** recruit 30, about
20-24 expected to finish; success is at least 70% of the students still in the pilot in its last month
using Knowlu 4+ days a week (the earlier 7 of 10 form stands), supporting: every student reaches a correct
"what's next" in their first session with no help, and none misses a deadline Knowlu had the information
to catch. Recruiting starts November 2026, with CAS's help. The length is still Quinn's at entry.

It holds (items marked "MVP since 2026-10-18" were moved to the MVP by Quinn's session-5 ruling, §1.2, and are
built there, not here; they stay listed as ruling 10's original list):
- **Production parity** (MVP since 2026-10-18, L9): §4's checklist, in order, less the two-desktop proof (now Launch's).
- **v0.1.1, built by CI** on Quinn's word, with the updater proof from 0.1.0 (C0 Task 5's Step 4).
  C0 Task 6's findings (recorded 2026-09-22) stand: the one `%LOCALAPPDATA%\Knowlu\` folder; the
  uninstall key by product name; the timing-sensitive vault-lock test; COM initialisation before
  `ShellExecuteW`; the app build blanking `target\<profile>\knowlu-engine.exe`.
- **Privacy bump #1, with one lawyer read** (split 2026-10-18: the bump itself is MVP since 2026-10-18, L4's interim bump with no lawyer read, and it is the bump #1 the release guard below, `PRIVACY_BUMP_1` and the specs name; the lawyer read stays here, and its version re-prompts everyone before the first Pilot student): the page names ruling 12's kept Blackboard session and
  the grades the account holds; its text, its Effective date and `PRIVACY_VERSION` move in one PR
  (`app/src/account.rs` requires it), L4's, no later than the first release from a main carrying the
  suspended grades gate, the Gmail row or email forwarding (the release guard below). The page text
  also covers spec §7's "kept sign-ins at every school, for now" paragraph, one of the email spec's
  seven §7 drafts that §2's L4 row names (T13a never listed them here). **The re-consent screen** (MVP since 2026-10-18, L4) for a `privacy_version` change (R-PS-4) ships with it. **Bump #1 and the screen are built (2026-10-20, L4, `d4ee7ab`, version `2026-10-20`, PR pending at T17):** the interim bump's lines in this item are done; the lawyer read of that page, and the re-prompt it carries, are still owed before the Pilot, and the panel's `PRIVACY_CHANGES` key is built for it. The lawyer-read delta is `docs/notes/2026-10-19-privacy-bump-1-lawyer-delta.md`.
- **The UA registrar** (the commitment model's phase 3; draft PR #19, `p3-registrar`; **MVP since 2026-10-18, lane L5a**, merging before L5): its spec
  (`docs/specs/2026-09-26-commitment-model-phase3-design.md`, on the branch) revised to apply-and-list
  (ruling 3's consequence, tested by `journal::human_edited`). Done 2026-10-18: the R0 spike, the R24 and G2-G5 rulings. Done 2026-10-20: the engine and app work (B1-B4) and these docs (B6); left: B5 (the page), B7 (whole-branch review), B8 (merge), and B9's live proof at the machine (L5a's row, §2). The registrar never shares the kept
  Blackboard profile.
- ~~**The local model runtime removed**~~ (MVP since 2026-10-18, L6): **done in lane L6** (branch `l6-runtime-removal`; PR number,
  merge sha and date are written here by the controller at the merge, T8). `engine/src/runtime.rs`, `app/src/inference.rs`,
  `SUPPORTED_RUNTIMES`, the settings row and the wizard's offer are gone; `judge` has one model, `CloudModel`, and no account
  is `judge (skipped: no account)`. `engine/tests/no_local_runtime.rs` fails if any of it returns. The ignored-test count is
  three. CLAUDE.md's four sentences stay for Quinn's edit at the merge checkpoint (the lane plan's §10).
- **Two issues shown in the app** (MVP since 2026-10-18, L7; built on branch `l7-named-issues`, cloud, engine and read
  model done, PR pending at T8; plan `docs/plans/2026-10-19-l7-named-issues-plan.md`): OpenRouter's 402 (payment required)
  as a named issue (`unavailable: "out of credit"` on the judge reply; `judge-service:out-of-credit` heads-up) instead of
  quiet model failures, and "source went quiet" (`google_accounts.status = 'quiet'` after 7 days (Quinn's Q3, 2026-10-19);
  `/gmail-read` answers `went_quiet`; `gmail-source:quiet` heads-up). Both reach the app as `issues_panel.sources` in the read
  model (`docs/surface/anatomy.md` §4.1); the console page renders them (T5), source rows first.
- **The sender on a Gmail card** (Gmail connect spec, Q7 (c), D15): the MVP card shows its Gmail
  attribution and the model's reason, no sender; storing and showing the sender's display name lands
  with the lawyer-read version of bump #1 (a Pilot item, before any pilot student connects Gmail, D15;
  L4's interim bump does not carry it), whose page then adds "and who the message was from" (spec §6 item 5).
- **`calendar.readonly` verification submitted** (a sensitive scope: lighter review, no CASA).
- **The university-policy read for each other pilot student's university: SUSPENDED until 20 paying
  users** (Amendment 2026-09-30, A13). While it holds, the kept Blackboard session is offered at every
  curated Blackboard school; the review at the 20th paying account decides.

**Gate (reworded 2026-10-18, session 5; signed in the cloud design's Amendment 2026-10-18 by Quinn's delegated go, 2026-10-20):** no non-founder account exists before the re-consent screen,
the interim privacy bump and ruling 11's token have shipped; the token is done in Integrate. The
**lawyer-read version** of bump #1 gates the *Pilot*, not the friends' release: it re-prompts every
tester before the first Pilot (non-friend) student. Friends are non-founder accounts, so the
chat-exposed secrets (the prod database password, the Resend key, and the OpenRouter key that sits in a chat transcript) are rolled before them (§4's key-roll row). The
condition that no pilot student uses the kept Blackboard session before their own university's read
is recorded is suspended until 20 paying users (A13).
**Release gate:** no release is cut from a `main` carrying the Gmail settings row, email forwarding to
Knowlu, or the suspended grades gate (`POLICY_READ_GATE = Suspended`, which offers the kept Blackboard
session at every curated Blackboard school) until privacy bump #1 merges, which before the Pilot means
L4's interim bump carrying every sentence §2's L4 row lists (Gmail connect spec, Q8,
signed 2026-09-29; email forwarding spec D18 and D25, signed 2026-09-30). The email forwarding half is mechanical (D18, ruled 2026-10-04): `release.yml`'s first build step, `scripts/ci/privacy-guard.ps1`, fails the release while the mail code is in the tree and `PRIVACY_VERSION` is on or before `2026-09-24` (`engine/tests/workflows.rs` runs it); the Gmail row and the grades suspension are still held by hand. The guard reads only `PRIVACY_VERSION`, never the page, so it passes L4's bump whatever the text says: the sentences are held by L4's pins and page review, and checked by hand before L10's tag. **Ruled 2026-10-18 (session 5, lane L4):** friends get an honest interim bump now (the page says what the app does today, `PRIVACY_VERSION` moves so testers accept it, the re-consent screen is built), and the lawyer-read version re-prompts everyone before the Pilot; the lawyer read is no longer a gate for the friends' release. **Done on the L4 branch 2026-10-20 (`d4ee7ab`, version `2026-10-20`; PR pending at T17):** the bump #1 hold on the Gmail row, email forwarding and the suspended grades gate lifts when that PR merges.

**Open question for Quinn, at Pilot entry:** ruling 10 names the Pilot's contents, entry and gate but
no exit. This section reads the exit as "the measure set at entry is met, and Quinn says so" (the measure
is ruled, above; the exit wording is still unsigned).
Launch's exit is likewise unnamed; §3 reads it as "everything under Launch is done, and Quinn says
so". Quinn rules on both exits at Pilot entry.

### Launch

**For the student:** any US undergraduate can pay $12.99 every 4 weeks (or $84.37 a year) and use Knowlu on more than one desktop.

It holds:
- **C5, the relay fetch** (`docs/specs/2026-09-17-c5-relay-fetch-design.md`; its plan, 12 tasks,
  reviewed through three fix rounds, `docs/reports/2026-09-17-c5-relay-fetch-plan-review.md`). Branch
  `c5-relay` is empty. The pre-flight (36 amendments, taken at `86a1482`) is re-run first; the
  two-desktop session's G1–G4 and C5's consent question 15(d) come due here.
- **Two-desktop, Plans 1–3 and the two-computer live proof** (`docs/specs/2026-09-25-two-desktop-design.md`;
  draft PR #20, frozen at `3e6c3f5`): deterministic ids for imported notes and the device fetch-turn
  lease (Quinn's "both" of 2026-09-24). Plan 1's Tasks 1–6 are built; Task 7 re-runs from its brief;
  the branch needs a rebase, and its whole-branch review re-reads Tasks 1–4 at xhigh. Until it ships,
  Knowlu is one computer per student. Any migration that redefines `sync_notes_path_check` is a new
  file stamped after every existing one and restates the full union, so Plan 2's `000200` re-stamps.
- **Privacy bump #2.**
- **`gmail.readonly` verification and the annual CASA**, or Quinn accepts the 100-user cap.
- **Lawyer sign-off** (unless it moved to Pilot entry); each university-policy read and the widening checklist that decides how
  reads cover every university Launch opens to (suspended until 20 paying users: Amendment
  2026-09-30, A13); tax registration; code signing (Azure, §4); the
  private-repository decision (ruling 13; the laptop runner comes back only once it is private).
- **From C4:** the telemetry class-(c) toggle UI (the eval seed stays empty until it ships), and a
  custom functions domain or a redirect to a page on `knowlu.com` for the Google callback's pages
  (m148).
### Beyond

Each VISION phase that makes the morning answer better, in the vision program note's order: the main
page (domain strip, free time, all clear, today's schedule); GPA and exam prep (the syllabus read
left Beyond for the MVP's wave-1 lane L5: cloud ruling 5 as amended 2026-10-19, see §3's MVP); quick capture; nudges and lock-in;
the assistant; the Outlook calendar and more homework platforms; the dedicated Knowlu calendar in Google and
Outlook. Also here: stream J's T0, T5 and T7, and the `origin` split for Calendar-API rows (so
ICS-derived events can rejoin the training export). J's T6, the calibration harness, stays parked until
real corrections exist. Per feature: a signed spec, a plan, a review, a merge and a live proof.

### History: the C-series, closed at C3′

§1 holds the record of each (now in `docs/reports/2026-12-01-handoff-history.md`); the reports are in `docs/reports/`.
- **C0, the CI release:** PR #3 (`1b7bbea`), the unsigned switch #7 (`dcd26aa`), the release speed-up
  #8 (`274e137`); **v0.1.0 published 2026-09-17**, unsigned. Azure signing is Launch's; 0.1.1 is the
  Pilot's.
- **C1, accounts:** PR #2 (`82dcc04`). **C1b, sign-in:** #9 (`7477ec5`). **C1c, the first day:** #13
  (`f30da69`).
- **C2, the judgment service:** #4 (`666d458`), the provider swap #5 (`e58b2c8`), the Google reconnect
  fixes #6 (`0b6710f`). Production has it: the 2026-11-21 read found all 42 migrations applied (§1).
- **C3, sync:** paused at Task 3 on 2026-09-17 and superseded by the Amendment 2026-09-17.
  **C3′, the account vault:** #15 (`e2ce40c`), the last C-phase.
- **C4** is no longer a phase: ruling 10 spread its rows over the stages above (Gmail connect to the
  MVP; runtime removal, re-consent, 402 and "source went quiet" to the Pilot, and on 2026-10-18 (session 5, §1.2) on to the MVP as L6, L4 and L7; the (c) toggle, the
  widening checklist and the functions domain to Launch; the Calendar-API origin split to Beyond).
  **C5**, the relay fetch, is Launch's. The instruction of 2026-09-26, "reach the beginning of C4", is
  superseded.
- **Jev System One:** closed for the judgment service (§1's C0 block, now in `docs/reports/2026-12-01-handoff-history.md`).
- The sequence that stood here until 2026-09-29 (the numbered C-order and the 2026-09-25 resume point)
  is in git at `86a3431`.

## 4. Quinn's queue, by stage — one at a time, when reached, with the context

Open items first, in §3's stage order; the second table is the record of what is done or decided,
kept as it stood. Nothing is pre-authorised: a push that carries code, a merge, a deploy, a secret or
a spend is asked at the time.

### Open

| Stage | Ask | Context to give them |
|---|---|---|
| Integrate | ~~**Merge the flake-fix PR, then the token PR**~~ **Done: #21 and #23 merged** | Asked one at a time at merge time, each in one line with the evidence (the contract-reviewer's verdict, green CI). §3's Integrate items 1–2. |
| Integrate | **Check, then if missing push, migration `20261002000100_refund_failed_call.sql` (it defines `refund_call`) to staging. The ledger records only `db push 20261002000200_mail.sql` (2026-10-05) and no row for this one: run staging's `migration list` first. If it is missing, push it (`db push --include-all`). L3 redeploys none of `judge-task`, `judge-event`, `judge-email` and `gmail-read` until it shows applied. Then to prod on Quinn's word** | Refunds fail silently without it: the functions call `refund_call`, and a missing function is not an error the student sees. The controller runs it; production waits for Quinn. |
| Integrate | ~~**Go for the staging deploy**~~ **Done: the staging gate passed 2026-09-30 (§3's Integrate item 3), and email's T18a staging deploy went out 2026-10-05** | Not to be asked again. Nothing touches production without Quinn's word (the L9 rows). |
| MVP | ~~**Sign the Gmail-connect and M2 specs** (one sitting), later the events spec~~ **Done: Gmail #26, M2 #27, events #31 merged** | Each after its research and spec review. W1's research left 13 questions for these specs; they are asked inside the specs, not separately. |
| MVP | ~~**Merge M1**~~ (merged #25), then **the founder's grades proof** (passed 2026-10-02 through the suspended gate; the score fix is session 5's L2) at the machine | Merge on Task 9's whole-branch review and green CI; `20260929000100` then goes to staging. Bump #1 owes the privacy page, its date, `PRIVACY_VERSION` and `PRIVACY_BUMP_1`; The proof runs in the Blackboard sign-in window on a dev build of `main` and waits on no policy read (A13; §3's MVP lane 1). |
| Review | **A13's review at the 20th paying account** | Ruling 12's policy-read gate is suspended until then (A13); the controller checks a count-only query at each milestone and asks. "Record UA's university-policy read" has left the MVP queue. |
| MVP | **Email forwarding: what is left of T18** | Checkpoint D is closed (2026-10-04) and the staging secrets are set: the email ledger's row of 2026-10-05 (T18a) records that Quinn created `knowlu-mail-runtime`'s key and set `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` from their shell, so **do not ask for either again and do not make a second key** (a second or rotated key mid-proof would break the running one). Still Quinn's, one at a time: (1) PQ3, whether to build the digest (T16); (2) PQ10's Canvas and zyBooks templates, pending Quinn's forwarded sample emails (PQ13, PQ14, D18 and Q2 resolved 2026-10-04); (3) S6 (M365 test tenant; pace constants provisional); (4) T18b and the sign-ins at the machine (S1-S3, G1-G3); (5) T18c's cleanup; (6) the merge word. The controller generates `MAIL_ADDRESS_KEY` and `MAIL_ENC_KEY` blind. The runbook is `cloud/supabase/README.md`'s mail section. |
| MVP | **Mark each P6 item do or cut** | The four items are in §3's MVP lane 5, sized as a list first. |
| MVP | **Roll staging's `OPENROUTER_API_KEY`** | Staging's secret holds Quinn's temporary key (set 2026-10-02, after the old key of 09-16 proved dead and every event judgment failed). When that key is rolled, update staging again, and the GitHub secret the eval gate reads too if it is still the old key. |
| MVP | **Say "MVP reached"** | Once the parity audit re-run shows no open row and the grades proof has passed. |
| Pilot entry | **The pilot's shape** | Ruling 10: the number of students and their universities, the length and a measure from VISION's successes 1, 2, 5 and 6. Whether pilot students pay is ruled (no; Amendment 2026-10-16b), which also gates any outside paid sign-up (lawyer, tax, signed installer: §3's Pilot). **The measure and size are ruled (2026-10-15: 30 recruited, at least 70% of those still in using it 4+ days a week in the last month; §3's Pilot).** Still open: the length, and the Pilot's and Launch's exits, which ruling 10 leaves unnamed (§3). |
| MVP (session 5, open) | ~~**Confirm the page-publish order**~~ **Confirmed by Quinn's delegated go, 2026-10-20 (session-5 ledger, the RULING row of 19:35Z: "whatever you need my permission for, go for it")**; still open: **which Resend key is live** | The controller's ruling stands: L10's first tag publishes the interim privacy page, between L9's steps (2) and (4), because `release.yml` is the only deploy path for `site/`. Cost if wrong: that tag ships before prod holds its secrets, so a friend who installs it early sees a sign-in that cannot judge. The alternative, a site-only deploy workflow, is not taken. **Still Quinn's, as a question of fact that the go cannot answer:** which Resend key is live, the 09-14 one or the 10-0x one (the key-roll row below rolls whichever is live and deletes both). The OpenRouter roll itself is the key-roll row's. |
| ~~MVP (session 5)~~ done 2026-10-20 | ~~**Sign Amendment 2026-10-18 to the cloud design**~~ **Done: signed by Quinn's delegated go, 2026-10-20 (session-5 ledger)**, as the cloud design's Amendment 2026-10-18 (after Amendment 2026-10-19) | It records Quinn's 2026-10-18 rulings, each quoted from its dated ledger row (the email ledger's MVP-planning rows; the session-5 ledger's #19 row): ruling 10's *Gate* reworded (§3), and production parity (L9), the interim bump #1 with re-consent (L4), runtime removal (L6), the 402 and quiet issues (L7) and the UA registrar (L5a) built in the MVP, plus L8 and L10. Bump #1 is Amendment 2026-10-19. `CLAUDE.md`'s matching lines were L6's (PR #50); no other line follows. **Left open there for Quinn:** whether the MVP's exit gains the friends' finish line; whether L10's releases satisfy the Pilot's v0.1.1 item. The `VISION.md` wording for the friends' MVP (its Build order and pilot paragraph) was ruled 2026-10-20 as the recommended option under Quinn's delegated go: the amendment quotes the replacement text, and `VISION.md` carries it with its marker. |
| ~~MVP (session 5)~~ done 2026-10-20 | ~~**Sign the C3 and L8 specs**~~ **Done** | The M365 redesign (`docs/specs/2026-10-10-m365-backfill-redesign.md`) is signed by Quinn's delegated go, 2026-10-20; its status line now carries the header Quinn ruled in C3 Q6 (2026-10-19): "decisions ruled 2026-10-11/13/18; live gate closed 2026-10-18". That was C3 plan R12's header step, so R12 has nothing left to do there. The friends-testers spec was already signed by Quinn's own word, 2026-10-19 (session-5 ledger: "signs the L3 … and L8 … spec headers"), and its Amendment 2026-10-20 by Quinn's Q1, Q7 and §8.3 rulings. Its header is unchanged. |
| Before friends' accounts (ruled 2026-10-18, session 5 §1.5/§2: "roll it before friends"; was "Pilot, before parity") | **Roll the prod database password, the Resend key and the OpenRouter key.** The database password and the 09-14 Resend key were pasted in chat on 2026-09-14; the Resend key used for the W5/W7 sends was pasted on 10-0x (roll whichever is live, and delete both); the OpenRouter key is the temporary one in a chat transcript (also staging's, next row). Friends are the first non-founder accounts, so the roll comes before L8's comp accounts and L10's tag, and **before L9's step (4) sets prod's `OPENROUTER_API_KEY`: set it to the new key, never the exposed one** | Database: reset at `https://supabase.com/dashboard/project/jxthohvwrijwtuwlglan/settings/database`; nothing else references it. Resend: create the new key, then on **both** projects `supabase secrets set EMAIL_API_KEY=… SMTP_PASSWORD=… --project-ref <ref>` and `$env:SMTP_PASSWORD=…; supabase config push --workdir cloud` while linked to each (`link --project-ref <ref> --password ""`), **then** delete the old key — the other order breaks sign-in mail. `BILLING_JOBS_TOKEN` and `SOURCES_ENC_KEY` on prod were generated on this machine and never shown; they need no roll. |
| MVP (L9; was Pilot) | **Production parity** (rewritten 2026-09-29): production held C1's seven migrations and eight functions of 2026-09-14 and live billing when this row was written (this file's later records: production deploys of 2026-11-10 and a migration of 2026-11-11, and the 2026-11-21 read of 42 of 42 migrations in §1) | **The checklist, in order.** The controller runs it with Quinn's secrets, from a scratch copy of `cloud/supabase` linked to `jxthohvwrijwtuwlglan`; Integrate's staging runbook is its rehearsal.<br>**(1) Read prod's `migration list`, then one ordered push** (`db push --include-all`) of everything missing, in filename order: C2's `20260911000100`–`000900`; C3′'s `20260912000100`–`000400`; the provider swap's `20260916000100`; `20260917000100` (C1b) and `20260922000100`/`000200`, if the list lacks them (the checklist of 2026-09-24 did not name them, so they may already be there); J's `20260922120100` and `120200`; C1c's `20260923000100`; the commitment model's `20260926000100`; M1's `20260929000100` (M1 merged); the Gmail connect stream's `20260929000200_gmail_disconnect_purge.sql` (it sorts after M1's), which must reach production before the first release that carries the Gmail settings row, or a production Disconnect keeps `gmail_queue` and `gmail_seen` rows while bump #1's page says they are deleted; `20261002000100_refund_failed_call.sql` (PR #33, already on main, so it is not held for email: `judge-task`, `judge-event` and `judge-email` call `refund_call`, so it goes in before any of their redeploys); then email's three, in filename order: `20261002000200_mail.sql`, `20261005000100_mail_claim_max_tokens.sql` (the `mail_claim` max_tokens 640 to 1024 re-pin) and `20261020000100_mail_max_tokens_repin.sql` (T18b's re-pin: `mail_resolve` 640 to 1280, `mail_claim` 1024 to 1536; `docs/reports/2026-10-20-email-forwarding-pin-check.md`; confirm prod's two `models` rows match staging's), only once the email lane has merged; then the later lanes' migrations as each merges, in stamp order (L3, L8's `<stamp>_testers.sql`, L5, L1), each followed by its function redeploys in (2).<br>**Checked against staging runbook §9** (2026-09-30): this list already names C1b's three (runbook rows 22-24), J's two (25-26), p1's one (28), M1's (29) and Gmail's (30); the runbook's rows 8-30 are only the migrations of that date, so the email migrations and every later lane's migration are past the runbook: read prod's `migration list` against filenames, not against "rows 8-30".<br>**(2) Functions** (`functions deploy … --use-api`), each only after the migrations it reads:<br>• C2's eleven, with `gmail-read` never before `20260922120200`, and `judge-task`, `judge-event`, `judge-email` and `gmail-read` together straight after J's two;<br>• C1b's changed ones;<br>• `account`, redeployed after the migrations;<br>• `gmail-read` and `google-connect`, redeployed after `20260929000200` (the Gmail connect stream changed both);<br>• `sync-push` and `sync-pull`;<br>• `ingest-coursework`;<br>• the telemetry handler (#12's F7) before any release whose engine carries F8.<br>• email forwarding's six (`mail`, `mail-inbound`, `mail-process`, `mail-canary`, `mail-pull`, `mail-resolve`), after `20261002000200`, with the three Vault entries (`mail_process_url`, `mail_canary_url`, `mail_jobs_token`) in place first so the cron does not raise.<br>• later lanes' redeploys, after their migrations: L3's judge functions, and L8's `billing-checkout` and entitlement (`GET /entitlement` must answer the comp grant) before any friend signs in on prod; without them a friend's engine refuses coursework, ingest, grades, judge and sync after the 72-hour grace and the overlay asks them to subscribe, against ruling §1.4 (friends get the app free).<br>**(3) Privacy bump** live on `knowlu.com` (the only path that deploys `site/` is `release.yml`'s Pages publish on a `v*` tag, so the page goes live with L10's first friends tag: **that tag is cut after L4 has merged and steps (1)-(2) are done, and before step (4)'s Google secrets**; L10's install and updater proofs follow step (4). Confirm the page by fetching `knowlu.com/privacy` (the `.html` form answers 308 to `/privacy`, so fetch with redirects followed) and reading its date, and that it has the Google-connection entry and no longer says "Gmail is not connected in this version", since a version check alone passes a page without them) (for the friends' release, L4's interim bump, with no lawyer read: ruled 2026-10-18; the lawyer-read version of bump #1 replaces it before the Pilot and re-prompts everyone), before any release that uploads note text, before the first non-founder account **and before step (4) sets the Gmail project's `GOOGLE_CLIENT_ID`** (Gmail connect spec §6: the released 0.1.0 can connect Calendar the moment that secret exists, and the page must disclose the stored connection first); the re-consent screen ships with it.<br>**(4) Prod settings and secrets, which Quinn owns:** `OPENROUTER_API_KEY`; the Gmail project's `GOOGLE_CLIENT_ID`/`GOOGLE_CLIENT_SECRET` with the prod callback added, only after step (3); C1b's two auth settings (the next row); email forwarding's secrets by name (`cloud/supabase/README.md`) **and production's own receiving domain** (its own SES domain, rule set, bucket and topic, the topic's `SignatureVersion` set to 2 before the subscription; staging's `in.knowlu.com` receiver is not reused), after step (3).<br>**(5) Proofs:**<br>• the staging smokes repeated on prod;<br>• a staging proof that a slot and *Sync now* run **more than an hour** after the last session refresh and sync rather than say "signed out" (confirm prod's `jwt_expiry` is 3600).<br>The two-desktop live proof that stood here moved to Launch (ruling 10).<br>**(6)** Then the updater's second tag (v0.1.x+1, for L10's update proof), on Quinn's word; the first tag is step (3)'s. |
| Pilot | **C1b's open sign-in settings** | From the record's C1b row: (6) on **both** projects, Authentication → Providers → Email → *Confirm email* OFF and Authentication → Rate Limits → *Emails sent* 20 per hour (still open 2026-09-22: the API showed both unchanged; the project default of 2 an hour blocks a pilot); confirm the sign-in Google client is in the new project with publishing status In production; and the two decisions ruled by the controller pending Quinn's word — the card stays required at checkout *(settled by signed text: "14 days free, with the card taken first", Amendment 2026-11-10 and 2026-11-17)* (R-C1b-2), and whether to turn on `[auth.captcha]` for the sign-in endpoints. |
| Pilot | **Privacy bump #1: the lawyer read, with P5's eleven facts** | **Since 2026-10-18 the page sentences this row drafts (M1's, the interests sentence, the Gmail connect sentences) go on the page first in L4's interim bump, with their page tests (§2's L4 row); what stays in the Pilot is the lawyer's read of that page and of the terms with P5's facts, and the lawyer-read version re-prompts everyone.** The page names ruling 12's kept Blackboard session and the grades the account holds (M1's sentences, drafted in the grades spec's §11). `docs/reports/2026-09-10-c1-quinn-packets.md` (P5 section) lists what only Quinn can settle in the drafted `site/privacy.html` and `site/terms.html`: the legal entity's name, the `support@` and `security@` mailboxes (they forward; the C1 record, `docs/reports/2026-12-01-handoff-history.md`), Alabama as governing law, that the draft carries **no arbitration clause** (informal resolution then the courts — the lawyer's call), and the Stripe Dashboard settings the terms assume. Hand the two pages to the lawyer with that list. **The interests sentence** (M2 editing spec §5, Q8, signed 2026-09-29): the page's list of what travels to a model must also carry, or say in the same facts, *"…your stated preferences and grade weights, and, when a campus event is judged, the event's listing and up to the first 600 characters of the interests you have told Knowlu."* Interests reach the event judge for the first time with M2's editor and no code gates it; this sentence is the guard. **The Gmail connect sentences** (Gmail connect spec §6, Q8 (a1) and Q9 (a)(ii), signed 2026-09-29; drafted there, never written into the page by that stream, which leaves `site/privacy.html` and `PRIVACY_VERSION` untouched): (1) the parenthesis "(Gmail is not connected in this version of Knowlu; the app will say when it is.)" goes, and the disconnect sentence becomes "Disconnecting (in Settings, at any time) revokes our access at Google and deletes the stored connection, our list of which emails we have already read, and any proposals from your mail that had not reached your computer yet. The record of what Knowlu decided about each email, including its message id, stays until you delete your account. Google holds Calendar and Gmail as one permission, so disconnecting one disconnects both."; (2) "What we collect" gains *Your Google connection, if you make one*: the permission Google gave us (stored encrypted, never sent to your computer), the Google account's id and email address (so the app can show which account is connected), which of Calendar and Gmail you allowed, when you connected, and whether the connection still works; deleted when you disconnect or delete your account; (4) "How long we keep it" gains a Gmail bullet: our list of the emails we have read for 30 days, a proposal waiting to reach your computer until it does and then 7 days, both deleted at once by a disconnect or an account deletion, and the record of each decision, message id included, kept until you delete your account (the PR re-reads the 30 and 7 days in `20260911000900_final_review_fixes.sql` before quoting them). (Item 3 needs no page edit: the engine now proposes every Gmail item, so the page's existing sentence is true.) **The four page tests** (spec §8.5): (a) the page no longer contains "Gmail is not connected in this version"; (b) the disconnect sentence names Calendar and what the migration deletes, says the record of each decision stays until the account is deleted, and no sentence says a disconnect deletes message ids; (c) "What we collect" has the Google-connection entry and "How long we keep it" has the Gmail bullet; (d) the page's date equals `account::PRIVACY_VERSION` (already pinned by `app/tests/static_assets.rs`, which stays green). |
| Pilot | **Submit `calendar.readonly` verification** | The sensitive scope: lighter review, no CASA. The homepage and privacy URLs are live. The P4 texts are in `docs/reports/2026-09-10-c1-quinn-packets.md`. |
| MVP (L5a) | ~~**The registrar's R0 spike, at the machine**~~ **Done 2026-10-18** (with Quinn signed in); the live proof that remains is B9 | B9 needs Quinn's own university sign-in at the machine, on a dev build of `main` after #19's merge; it decides whether the friends release carries the registrar button (ruling 8). |
| MVP (L5a) | ~~**Two registrar choices not yet ruled**~~ **Ruled 2026-10-19 (Quinn)** | (1) Registrar `EXAM` meetings are **skipped and counted** (plan §8 Q10 (a)); a registrar final is not written. (2) Approving a Google class card for a course the registrar already holds is stamped `superseded` (Q12). (3) B9a's registered status codes join ruling 8's conditions (Q11, yes). Also ruled with them: `CLAUDE.md`'s `commitments` line and ruling 7's sentence (spec A2 Decision 3), now in `CLAUDE.md`. |
| MVP (deferred, named) | **Registrar `EXAM` meetings: skipped and counted; a later lane decides (b) listed-never-written or (c) written as a hard dated `exam` note** | No lane owns registrar finals until a later lane takes this row: L5's amended §9 designs no finals rule of its own, and the engine only counts them under `dropped.exam`. The options and costs are in spec `docs/specs/2026-09-26-commitment-model-phase3-design.md` (D3 amendment, "`EXAM` meetings") and the close-out plan's §8 item 10. |
| Pilot, ongoing | **Keep the OpenRouter account funded, with its low-balance email** | OpenRouter is prepaid credit: an empty balance answers 402 on every call, which the device reports today as `model failed` for every item. Quinn enabled auto-top-up on 2026-09-16; the $2 per-account ceiling stays as the runaway guard. The in-app 402 issue is MVP work (L7; §3 lists it as ruling 10's original Pilot item). Rotating the OpenRouter key before friends is ruled (the key-roll row above); the timing after that stays Quinn's. |
| Pilot (not an ask) | ~~**`_shared/db.ts` `authGetUser` answers `null` for any non-OK `/auth/v1/user`**~~ **Done (H-11): #96 merged 2026-12-01, and the engine half, #110, 2026-12-02; staging holds #96, production does not (§1, the v0.4.2 block)** | `requireUser` turned that into 401 "the session is not valid", so a 5xx or a rate limit from the auth server read as a revoked session (seen once on 2026-09-14, transient). Now only a 400, 401 or 403 carrying one of six auth error codes reads as signed out; anything else answers 503 "the session could not be checked; try again", and the engine's judge arm stops after one probe on it. Production's deploy waits for Quinn's word. |
| Launch | **Azure** (P1) — code signing, the goal since the unsigned switch (PR #7, 2026-09-17). **Unblocked 2026-10-16: Quinn has an ID now;** friends' releases stay unsigned (2026-10-18) and signing waits for the paid release | Trusted Signing account + certificate profile; an Entra app registration with a federated credential of **entity type Environment, value `release`** (subject `repo:quinnhall07/knowlu:environment:release`, issuer `https://token.actions.githubusercontent.com`) — **not** the tag pattern the plan first said; role *Trusted Signing Certificate Profile Signer*; then tenant/client/subscription ids, endpoint, account and profile names (none secret). Then the secret and the three variables, delete `RELEASE_AUTHENTICODE`, and the next tag ships signed. |
| Launch | **`gmail.readonly` verification and the annual CASA, or accept the 100-user cap** | The restricted scope; Gmail stays in Testing mode (seven-day refresh tokens) until it lands. |
| Launch | **The two-desktop live proof** (moved from production parity's step (5) by ruling 10) | Two computers on one account, after Plans 1–3 merge (§3's Launch). The lease covers the mail pass and the slot's `mail` step too (email forwarding spec §9): until it ships, forwarding is one computer per student. |
| Launch | **Lawyer sign-off, tax registration, the private-repository decision** | The lawyer's open call includes whether the annual reminder must name the next charge date (R-C1-18). The repository is public (ruling 13); while it is, no self-hosted runner is registered. |
| Any time (trigger, set 2026-09-30) | **Rule again on ruling 12's suspended policy-read gate at the 20th paying account** (email forwarding spec D25, A13) | Counted as an `active` paid subscription (`trialing` and founder-owned test accounts not counted); the controller's count-only query checks it at each milestone HANDOFF update, and Quinn rules before the next release tagged after it. Restoring the gate is one constant, `POLICY_READ_GATE = Enforced` in `app/src/grades.rs`, with its predicate tests already written. |
| Any time | **Rotate the Blackboard token and the Google Calendar capability URL** | Neither was regenerated as far as this file knows; both sat in a OneDrive mirror. |
| Any time | **Delete the old local copies** | `%LOCALAPPDATA%\quinn-ops\{dual,rehearsal,scratch,shots,…}` and the old `KnowluBackup\profile_*` mirrors, after two clean slots. |
| Later | **A co-founder** | Unowned, and VISION's only open decision with no next action. |

### Done and decided (the record)

| When | Ask | Context to give them |
|---|---|---|
| done | ~~Push `main`~~ — pushed 2026-09-09 night (`ce1f9ee`). ~~Archive `quinn-ops`~~ — archived the same night; 17 worktrees removed. | Left: Delete `%LOCALAPPDATA%\quinn-ops\{dual,rehearsal,scratch,shots,…}` and the old `KnowluBackup\profile_*` mirrors after two clean slots. |
| done | ~~The interim page~~ — Quinn ruled 2026-09-09 night: **no re-registration**; they go without a daily page until C1's wizard lands. |
| done 09-14 | ~~C0 T4, retire the old updater key~~ — the new pair's public half is in `app/tauri.conf.json` (**key id `97D52FF797E70A1B`**), the private half and its password exist only as the two GitHub secrets (set 2026-09-14 17:06 UTC, by the corrected block — PowerShell has no `<`). **Old key id `C2EC981122E1D2DF` is retired**: no install outside the laptop ever used it; the laptop's Credential Manager holds no `knowlu/updater-key*`; the OneDrive file and its version history are Quinn's to delete. |
| **decided 2026-09-17 — desktop only** (the cloud design's Amendment 2026-09-17, ruling 1; Quinn: "we're just going to ship the desktop app and orient our plan around that"; the account carries the student between desktops, ruling 2) | ~~Multi-device parity — web app and mobile with the desktop app, "complete parity, eventually"~~ | Quinn's question during C3: account data must be reachable from every device. What the signed direction already holds: VISION "desktop only at launch … mobile is a later port, and the shared Rust core is what makes it"; the business plan ("mobile becomes viable once generation is cloud-side"; "not every device needs every capability"); the market note's LTI line ("a web app … a new surface, not a port"); the cloud design's §13 parks mobile. What C3 already gives: the account's copy is opaque encrypted rows any client can push and pull (Task 3's Deno vector is the proof a JS runtime opens the envelope), and a second device restores from the journal. What is NOT designed: a browser or mobile client runtime for the engine (the shared Rust core as WASM / a mobile build; `wincred`, `ureq`, process spawning cfg-gated), a device-pairing flow so a new device gets the key from an existing one instead of a typed recovery code, and the per-device capability split (mobile reads and decides; desktop fetches portals). **P1 is unaffected:** option (a) is what every end-to-end product uses, and pairing is how new clients join it. Recommendation: a "Clients" section for the cloud design after C3 lands, signed by Quinn, before any web or mobile work; nothing in C0–C4 changes. |
| **Quinn, for C1b (asked 2026-09-17)**; its open parts are restated under Open, Pilot | **The Google OAuth client for sign-in, the two provider settings, the Stripe promotion code, the live Stripe setup task** | **(1)–(2) DONE 2026-09-17** (Quinn: "added the google oauth for supabase"; the controller verified without a key that `/auth/v1/authorize?provider=google` on staging and on prod each answer 302 to `accounts.google.com` with the project's own `/auth/v1/callback` as `redirect_uri`, scope `email profile`). Still to confirm from Quinn: that the client lives in the NEW project with publishing status In production (a Testing-status client blocks every address that is not a listed test user). **R-C1b-5:** the provider stays dashboard-managed — no `[auth.external.google]` block in `config.toml`, because the CLI (2.117.0) pushes only the properties the file declares and leaves the rest unchanged; every `config push` is preceded by `supabase config diff`, which must show no `external.google` change. Was: (1) A NEW Google Cloud project (not the Gmail one): OAuth consent screen External, publishing status **In production**, app name Knowlu, support email, homepage `https://knowlu.com`, privacy `https://knowlu.com/privacy`, scopes only `openid`, `email`, `profile` — no verification review, no 100-test-user cap; then an OAuth client of type Web application with the two redirect URIs `https://jxthohvwrijwtuwlglan.supabase.co/auth/v1/callback` (prod) and `https://brvhgbihxevrudqpulcm.supabase.co/auth/v1/callback` (staging). (2) Its client id and secret go into Supabase → Authentication → Providers → Google on BOTH projects (Quinn sets them; the plan names them). **(3) DONE 2026-09-17** — the 100-percent coupon with a promotion code exists in both Stripe modes (Quinn); the code text lives nowhere in the repo, the ledger or a log — Quinn holds it, the controller types the test-mode one into the staging Checkout for C1b's exit-gate proof. Was: (3) In the live Stripe dashboard: a coupon of 100% off, duration forever, and a promotion code on it, for Quinn's own account (the checkout function learns `allow_promotion_codes` in C1b). (4) The live Stripe account's setup-guide task ("Continue setting up your Stripe account": payouts or identity) — until it is done a live checkout session cannot be created, which is the likely cause of the failed checkout on 2026-09-17. (6) **STILL OPEN 2026-09-22 — the API reports both projects unchanged (`enable_confirmations` true, `email_sent` 2)**; Quinn set a rate limit somewhere that did not land and could not find the Confirm-email toggle; exact paths re-sent, or Quinn runs `supabase config push` in their own terminal with `SMTP_PASSWORD` exported (the file declares exactly the two settings). **Two dashboard toggles on BOTH projects, before C1b's proofs (asked 2026-09-17):** Authentication → Providers → Email → *Confirm email* OFF (the code mail is the proof of address; with it on, a new address gets a link and no code), and Authentication → Rate Limits → *Emails sent* 20 per hour (the project default of 2 blocks a pilot). The repo's `config.toml` declares both; the controller does not push it (the SMTP password is an env reference only Quinn holds). (5) **Two decisions the plan review surfaced (2026-09-17), ruled by the controller pending Quinn's word:** the card stays required at checkout for everyone (R-C1b-2; Quinn's own card sits under the 100-percent code and is never charged, or Quinn comps the subscription from the Stripe dashboard) — the alternative, a card-free 7-day trial for every student, rewrites the terms' auto-renew sentence with the lawyer and moves `TOS_VERSION`; and whether to turn on Supabase's `[auth.captcha]` for the sign-in endpoints (the anon key is public, so `/otp` is rate-limited only project-wide) — not built in C1b. |
| done 09-14 | ~~C0 T3 run, Cloudflare (P2, P3)~~ — the Pages project `knowlu` (direct upload) with `knowlu.com` as its custom domain, `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` set by Quinn (17:22 UTC); DNS has been on Cloudflare since the morning. `https://knowlu.com/` answers 404 from Pages until the first release deploys `site/`. P3 is therefore not late: the endpoint stays `https://knowlu.com/releases/latest.json` and Task 5 step 6 is not needed. |
| C0 T3 run (set 2026-09-14 except the Azure ones, which go with Open, Launch) | **Set the secrets themselves** | `gh secret set NAME --repo quinnhall07/knowlu < file` for `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`, `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`; `gh variable set` for `TS_ENDPOINT`, `TS_ACCOUNT`, `TS_PROFILE`. You name them, they set them. |
| C1 | **P2 is done on staging (2026-09-10 afternoon)** — Quinn pasted the Stripe test keys and the Resend key and asked the controller to set it up: product, two prices, a default portal configuration (cancel at period end, no survey), the webhook endpoint at `2025-03-31.basil`, all ten function secrets (the two random ones generated blind in the shell), the Vault token, the SMTP block pushed with `supabase config push`. Proven: every function answers its designed refusal, the webhook verifies signatures, the billing job ran end to end (200). **Live mode is prepared too** (R-C1-54, on Quinn's instruction with the live secret key pasted once): live product, prices, default portal, the webhook endpoint at prod's `stripe-webhook`; prod already holds `STRIPE_PRICE_MONTHLY`, `STRIPE_PRICE_YEAR`, `STRIPE_WEBHOOK_SECRET`. **Left for Quinn:** roll the **live** Stripe secret key now and set the fresh one on prod (`supabase secrets set STRIPE_SECRET_KEY=… --project-ref jxthohvwrijwtuwlglan`); roll the test secret key and the Resend key (all passed through the chat) and re-set `STRIPE_SECRET_KEY` on staging, `EMAIL_API_KEY`, `SMTP_PASSWORD`; set the Terms-of-service and privacy URLs in Stripe's Dashboard (Settings → Business → Public details) — the API has no field for them; verify `knowlu.com` in Resend once Cloudflare DNS exists (until then mail goes only to the owner's address, from `onboarding@resend.dev`). Google consent (two scopes) and the policy texts remain as the plan's P4/P5 say. **Prod rollout** (after the go): `supabase link --project-ref jxthohvwrijwtuwlglan` is Quinn's (database password); the controller then pushes the six migrations, creates the Vault URL, deploys the eight functions and re-checks the 401 from `/entitlement`. The e-mail provider is new (Resend free tier). A legal call is open: whether the annual reminder must name the next charge date (R-C1-18). |
| done 09-14 | ~~Checkout proof~~ — proven on staging (the C1 record, `docs/reports/2026-12-01-handoff-history.md`). The test subscription is on Quinn's account in trial until 2026-09-21; the portal or the sandbox Dashboard cancels it. | Left for real customers: the site must resolve (`knowlu.com/terms.html`, `privacy.html`) — Stripe accepted the URLs without checking them. |
| done 09-14 | ~~Step 4, the live Stripe Dashboard~~ — Quinn set the two public URLs and the tax code and **kept Managed Payments on (P3)**. | Left on Stripe's side: the live account's setup-guide task from the 09-11 mail ("Continue setting up your Stripe account" — payouts or identity), without which the live account cannot take a real payment. The first live Checkout is the verification of all of it. **Done 2026-09-24:** Quinn activated the live account, and the first live Checkout is proven end to end on prod (the C3′ record, `docs/reports/2026-12-01-handoff-history.md`). |
| done 09-14 | ~~Re-run the staging `config push`, delete the old Resend key~~ — done; the first re-run carried the wrong value (sign-in mail 500 until the second), then the two mail secrets matched and the old key was deleted. | The CLI's link lives in `<workdir>/supabase/.temp/` and was lost with the worktree; `link --password ""` needs no database password for `db query`, `config push` and `functions deploy` — only `db push` does (`SUPABASE_DB_PASSWORD`). |
| done 09-16 | ~~`OPENROUTER_API_KEY` on staging and in GitHub (P1)~~ — set by Quinn's own shell (`supabase secrets set OPENROUTER_API_KEY=<value> --project-ref brvhgbihxevrudqpulcm`) and as the GitHub secret the eval gate reads; `ANTHROPIC_API_KEY` is deliberately unset on both, the provider swap having replaced it. | Task 3's, Task 9's and Task 11's live smokes can now make a real model call through OpenRouter (`judge-task`, `judge-event`, `judge-email`). |
| done 09-17 | ~~The Google OAuth client and consent screen (P2), Quinn as the first test user (P3)~~ — P2 set by Quinn 2026-09-16 (18:08Z: `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` on staging; the Web client's redirect URI `https://brvhgbihxevrudqpulcm.supabase.co/functions/v1/google-callback`; `openid`, `email`, `calendar.readonly`, `gmail.readonly` on the consent screen; both APIs enabled); P3 done 2026-09-17 (Quinn the one test user; the live cycle is in the C2 record, `docs/reports/2026-12-01-handoff-history.md`). | The consent screen stays in Testing (100 test users, a warning screen, refresh tokens that die after 7 days) until verification: `calendar.readonly` first (sensitive), `gmail.readonly` behind verification and the annual CASA; the site must be live for the homepage and privacy URLs. Production needs its own client and redirect URI. |
| done 09-17 | ~~PR #6 (`google-reconnect`): the two fixes the P3 pass found~~ — merged `0b6710f` on Quinn's word; the functions that bundle the helper redeployed to staging from `main`; the worktree and the branch deleted. | `include_granted_scopes=true` on every ask (`google-connect/handler.ts`, 30cd8cb) and `rpcReply` for an empty RPC reply (`_shared/judge_db.ts`, b50d5ec); both proven live before their commits (the C2 record, `docs/reports/2026-12-01-handoff-history.md`). |
| done 09-16 | ~~Two eval-gate secrets~~ — `OPENROUTER_API_KEY` and `SUPABASE_STAGING_SERVICE_ROLE_KEY` (`gh secret set`), both set 09-16; the row named `ANTHROPIC_API_KEY` before the provider swap. | The eval-gate job in `ci.yml` needs both to run for real; it stays vacuously green without them because the seed is empty by decision (R-C2-E12) until C4's consented-corrections toggle fills it. |
| done 09-14 | ~~The archive read (P4)~~ — **Quinn declined: "All the info should come from onboarding and running it."** Nothing is ever read from the archived vault. | Ruling R-C2-E12 records the consequence: `cloud/eval/` ships schema + scrub + loader only, `run_eval.ts` reports `0 cases` and passes, and the gate becomes real as consented corrections accumulate. |
| split 2026-09-29 | ~~**What C2 left for C4, itemised**~~ — ruling 10 spread the rows over the stages (§3): the settings row's Google Connect/Disconnect (H9 phase (b); `set_google_calendar` is written with its row) and the incremental-consent button to the MVP; runtime removal, the re-consent screen (R-PS-4: required before any second account; the provider swap's 2026-09-16 bump shipped without one because Quinn's was the only account) and "source went quiet" to the Pilot; the class-(c) toggle to Launch; the Calendar-API `origin` split to Beyond. | — |
| decided 09-14, for C3 | **Restore from a backup: a link on the picker, built in C3** (Quinn, 2026-09-14). Was: no screen any more | §4.2's nine panels carry no restore panel and Task 17 built exactly those, so `restore_vault` has no caller; the picker's "use an existing vault" is the only route in, and Task 18 gives it a guard against pointing at a backup mirror. Decide: accept (a restore is "copy the mirror's `vault` folder somewhere and adopt it", documented), or ask for a small restore entry on the picker in C3 (sync). |
| C3 (paused; plan superseded 2026-09-17) | ~~**P1–P7 of the C3 plan**~~ — P1 settled as (c) and P2's screen removed by the amendment; P3 was asked 2026-09-17 (200 MiB, 400 days, human `op: set` records kept for ever — built to the recommendation on the paused branch); P4–P7 return in the C3′ plan where they still apply. | the plan's *Quinn-owned preconditions* table, asked one at a time when a task reaches them. |

## 5. Standing rules (the short list; `CLAUDE.md` has the rest)

- **Never touch `quinn-ops`** except the archive step. Never run any engine binary with `--vault`
  pointing at a real vault (Quinn's is the default vault folder now); tests use fixtures and
  temp copies.
- **No secret ever enters this repo, a log, a commit message, a fixture, a prompt or a test name.**
- **0 warnings is part of green**; the gate line `warnings: N accepted (.rsrc), N tallies, N other`
  must end in `0 other`. The eight frozen references and the three surface references are never
  regenerated.
- **Releases come only from CI** (`release.yml` on a `v*` tag); `scripts\release.ps1 -DryRun` is the
  only local use. No tag until C0 Task 4 has landed the new key.
- **Desktop safety:** never synthetic input; screenshots by `PrintWindow` only; never launch
  `knowlu.exe` against a real profile yourself — Quinn does.
- **Commits:** specific `git add`, message via `-F <file>`, trailers with **this session's** model
  name and URL.
- The controller rules of 2026-09-09 (docs-only pushes to `main` need no go; the controller watches CI
  runs for its implementers) are in `docs/reports/2026-12-01-handoff-history.md`, second heading.
- Line endings are the repo's: LF, `.ps1` CRLF, fixtures bytes.
- **Suite counts drift from the plan by design:** fix rounds add tests (R-C1-16). Every dispatch states
  the plan's number and the real one.
- **Stripe API `2025-03-31.basil` moved fields** — `current_period_end` onto the subscription item, the
  invoice's subscription under `parent.subscription_details`. Every new read of a Stripe object handles
  both shapes (R-C1-15, R-C1-17).
- **`_shared/tlds.ts` is a snapshot** (IANA version 2026110900): refresh it quarterly, next by
  2027-02-10, as a dated edit of the data and its version line, then re-run `output_policy_test.ts`.
  The output-policy boundary (PR #74) and its deploy times are in
  `docs/reports/2026-12-01-handoff-history.md`.
- **Subagent shells may lack Deno on PATH** (installed after the session started) — every dispatch
  carries the refresh line. `review-package` run from a worktree writes under that worktree's own
  `.superpowers/`: pass the OUTFILE argument.

## 6. Quick reference

```
cargo test --workspace                       # both crates; the gate CI runs
cargo build --release --workspace            # target\release\knowlu-engine.exe, knowlu.exe (+ WebView2Loader.dll)
.\scripts\release.ps1 -DryRun                # local bundle, unsigned, publishes nothing
.\scripts\ci\eol-check.ps1                   # the line-ending contract
.\scripts\scratch-vault.ps1 -Source engine\tests\fixtures\vault-full   # a throwaway vault
gh run list --workflow ci.yml / gh run watch <id> --exit-status        # CI
```

App data: `%LOCALAPPDATA%\knowlu\` (`profiles.json`, `profiles\<id>\`). Vaults: `%USERPROFILE%\Knowlu\<Profile>\`,
backups `%USERPROFILE%\Knowlu\Backups\`. The installed app: `%LOCALAPPDATA%\Programs\Knowlu\`.
