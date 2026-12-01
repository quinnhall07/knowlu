# v0.4.2: the privacy bump B2, with the consent and telemetry retention jobs (design)

**Status:** 2026-12-01. Round 1: `docs/reports/2026-12-01-b2-review.md`; re-review:
`docs/reports/2026-12-01-b2-rereview.md`, verdict PASS. Open items applied as worded after the re-review; not
reviewed again.
**Size:** Contract. It touches the privacy page, `app/src/account.rs` (on the contract list), the terms,
and adds three migrations (the third carries signed amendment D6, decision D7).
**Release:** v0.4.2 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md` §5.1 row B2 at `:684`, §5.8 row at
`:1198`). The plan with its fidelity ledger comes after this spec is signed.
**Authority, in order:** the cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`); the roadmap's
rulings (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md` §1, `:57-225`); the pilot amendment
(`docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md`, Q-P9 most of all); the signed legal
rewrite (`docs/specs/2026-11-17-legal-pages-rewrite.md`); `VISION.md`.

**Agents and models (Quinn, 2026-12-01).** Only the main session runs on Fable; nothing delegated does.
Each delegated agent gets its model and effort on dispatch: `contract-engineer` and `contract-reviewer`
Opus 5.5 `xhigh`; `cloud-engineer`, `console-ui`, `test-writer`, `reviewer` and `integrator` Opus 5.5
`high`; `implementer` Opus 5.5 `medium`; `docs-keeper` Sonnet 5.5 `high`; `planner` and `debugger` Opus
5.5 `xhigh`.

**How to read the tags.** Every proposed page sentence carries one source tag and one truth tag.
- Source: **[REWRITE]** is taken from the signed legal rewrite or from the page as published on
  2026-11-21 (which the rewrite and the amendment produced); **[NEW]** is new in this spec and has
  never been signed. Quinn reads every [NEW] sentence.
- Truth: **[TRUE NOW]** is true of the code on `main` today; **[TRUE WITH B2]** becomes true through
  code this PR carries; **[CONDITIONAL]** describes something not shipped yet, in the page's own
  "this version does not; the app will say when it does" form.
- **unverified** marks a fact this spec could not confirm, with the check that settles it. The reviewer
  starts there.

## 0. What B2 is, in one paragraph

The roadmap planned B2 as "publish bump A's text, the pilot form and the wizard line". That has already
happened. On 2026-11-21, Quinn ruled under Q-P9 to publish the rewrite's page, bump A, bump B and the
pilot amendment together, ahead of the code ("just publish even if the app doesn't reflect it… update it
before launch in January"), and PR #90 did (`HANDOFF.md:165-169`; `app/src/account.rs:24-25`;
`site/privacy.html:48-49`). So B2 has five jobs:
1. correct the published sentences that say less is sent, or more is deleted, than the code does;
2. apply rulings 20 and 21 and C17;
3. add what Google's verification asks for and the conditional entry for the failed-route report;
4. make the page's two retention promises, and its decision-record promise, true with code (C3, C4 and
   amendment D6);
5. move the terms by one version (SA-05's sites by kind, the Windows line, "about 3 days ahead").

It is one squash-merged Contract PR. It publishes only with v0.4.2's tag, and it re-asks every account
below the new version. Today those are Quinn's two accounts (ruling 48).

### 0.1 Facts that differ from the roadmap

Each of these was read in the worktree. The roadmap's own cites are older than the page.
- **P-1, X-1 and H-08 are done.** Bump A's text, the pilot form (`site/privacy.html:110`) and the
  pilot-privacy page are live at version 2026-11-21 (`site/privacy.html:48`).
- **B1 never shipped as its own bump.** The Link lines rode the 2026-11-21 page
  (`docs/specs/2026-11-19-v041-pricing-design.md:551-558`; `site/privacy.html:78, 127`). The one piece
  still owed is ruling 20's wording (D9).
- **Stale cites in the roadmap.** Constraint 3 (`:517-520`) says the page is 2026-10-20; it is 2026-11-21.
  Constraint 10 (`:552-554`) and §5.1 (`:699`) say `site/terms.html:16` reads "a Windows app". It does
  not: `:16` is `<meta property="og:title" content="Terms · Knowlu">`. The terms body says "a desktop
  app" (`site/terms.html:52`), and its only Windows word is "it can start with Windows" (`:109`). B2's
  row (`:684`) cites `site/privacy.html:59-60` for "Diagnostic logs". That entry is `:105-106`;
  `:59-60` is *What stays on your machine*, whose "app data leaves only in an issue report" also needs
  qualifying (D10). The syllabus cite `:21` (`:694`) is now `:68` and `:118`.
- **Two test files the older specs name are gone.** `app/tests/static_assets.rs` and `app/src/site.rs`
  do not exist. Their pins now live in `app/tests/bundle_config.rs`,
  `app/tests/ui_account_privacy.rs`, `app/tests/ui_wizard.rs` and `engine/tests/site.rs`.
- **The privacy guard needs no change.** `scripts/ci/privacy-guard.ps1:21, 34-44` blocks only a
  `PRIVACY_VERSION` on or before 2026-09-24. B2's later date passes.

### 0.2 What was read

- `HANDOFF.md` §1 and `VISION.md`.
- The roadmap: §1, §5.1, §5.3 part G, §5.6, §5.8, §5.25, §5.27 and the ledger rows.
- The rewrite (§0, D1-D17, §2, §3, §5-§8), the pilot amendment, the pricing design's D12,
  `docs/reference/price-change.md`, the syllabus spec §6, the M365 backfill spec §4.9 and the relay
  spec §5.
- `site/privacy.html`, `site/terms.html`, `site/pilot-privacy.html` and `app/src/account.rs`.
- `app/static/js/carried/reconsent.js`, `app/static/js/wizard.js`, `app/tests/ui_account_privacy.rs`,
  `app/tests/bundle_config.rs`, `app/tests/ui_wizard.rs` and `engine/tests/site.rs`.
- The account, billing-checkout, telemetry, ingest-calendar, judge-event, mail and mail-process functions.
- The accounts, deletion, telemetry, issues, judgment-service, Google, provider-swap, mail,
  Gmail-disconnect and client-table-rights migrations, `migrations_test.ts`,
  `cloud/supabase/tests/{01_coverage,05_functions,09_self_test}_test.sql`, `_setup.psql`, `_matrix.psql`,
  `cloud/eval/calibration_query.sql` and its test, `cloud/supabase/README.md`,
  `.github/workflows/{ci,site,release}.yml` and `scripts/ci/privacy-guard.ps1`.
- For review r1: the incident plan, `docs/reference/incident-plan.md`, as it stands on branch
  `docs/v042-incident-plan` (PR #95, not yet on `main`).

## 1. The published page against the code

The 2026-11-21 page was published ahead of the code on purpose (Q-P9). This table lists every sentence
that does not match `main`, so each one gets a decision rather than a default.

| # | Page sentence | What the code does | Kind | B2 |
|---|---|---|---|---|
| F1 | `privacy.html:118`: a zyBooks or VHL assignment is judged "never [with] its title or its text" (C15) | `task_request` sends `title` and `body` for every task (`engine/src/cloudmodel.rs:356-366`). C15 is planned for v0.5.0 (roadmap `:689, :2029`) | says **less is sent** than is | fix (D3) |
| F2 | `:154`, `:198` and the clauses at `:104` and `:204`: disconnecting Gmail deletes "the record of what Knowlu decided about each email" | `delete_google_grant` keeps every `judgments` row, `gmail_api` ones included (`20260929000200_gmail_disconnect_purge.sql:12, 24-41`), as Q9 (a)(ii) of 2026-09-29 ruled; signed amendment D6 (2026-11-21) reverses that ruling and the code was never changed | says **more is deleted** than is; Google user data | make true with code (D7) |
| F3 | `:199` "the decision records included", the table row `:179`, and "that mailbox" at `:104, :204`: disconnecting a forwarded mailbox deletes its decision records | `delete_mail_address` empties the six mail tables and leaves `judgments` alone (`20261002000200_mail.sql:371-386`); no `judgments` column names a mailbox (`:207-209` gives only `origin = 'forward'`) | says **more is deleted** than is | make true with code (D7, amendment D6's rule for rows with no mailbox) |
| F4 | `:78`: the agreement record keeps "the plan … the renewal terms you were shown" (ruling 20) | the checkout consent row keeps kind `auto_renew`, the terms version, `price_cents`, `ip` and the time (`billing-checkout/handler.ts:347-355`; `20260910000100_accounts.sql:36-45`) | says **more is kept** than is | fix (D9) |
| F5 | `:202`: consent records are deleted 3 years after the account is | no job; the purge stamps no date (`account/index.ts:119`) | retention promise with no code | make true (D13) |
| F6 | `:203`: events and corrections are deleted after 2 years | no job (`20260910000400_telemetry.sql` has none; no cron names either table) | retention promise with no code | make true (D14) |
| F7 | *This computer only*: `:52, :60-61, :63, :80, :145, :178, :197, :215`; `pilot-privacy.html:56` (C30) | not built (amendment §6, C30) | a feature not built yet | keep under Q-P9 |
| F8 | `:66`: "Knowlu asks at setup, with each kept sign-in already on and marked Recommended" (C31) | not built (amendment §6, C31) | a feature not built yet | keep under Q-P9 |
| F9 | `:95-96, :215`: the two setup answers (C16) | not built; planned for v0.5.0 (roadmap `:689`) | a feature not built yet | keep under Q-P9 |
| F10 | `:209`: if Knowlu closes down (C13) | not built; planned for v0.5.0 (roadmap `:1096`) | a promise kept by hand | keep under Q-P9 |
| F11 | the panel's lines: `reconsent.js:28` repeats F2 and F3, `:29` repeats F8 | as F2, F3, F8 | panel text | replaced by B2's key (D17) |

C32 (`:167`: forwarded mail is deleted the moment Knowlu is done with it) appears built: `finishItem`
deletes the stored object (`cloud/supabase/functions/mail-process/handler.ts:247-250`). The give-up
path is **unverified**. Check: the final-failure branch of `mail-process/handler.ts` reaches the same
delete. If it does not, F12 joins rule (a) below.

### D1. The truth rule for v0.4.2's page

**Decision.** B2 keeps Q-P9 for sentences that describe a privacy feature not yet built (F7-F10). It fixes
every sentence that says less is sent or kept than the code sends or keeps, or more is deleted than the
code deletes (F1-F4), and every sentence about Google user data (F2). F2, F3, F5 and F6 it makes true
with code; F1 and F4 it rewords. Every sentence kept under Q-P9 is listed on B2's ledger with the release
that makes it true.

**Reason.** Q-P9 is Quinn's most recent ruling on this, so it stands where its reason still holds:
nobody can choose *This computer only* or see a Recommended mark yet, so those sentences mislead no one
before launch. Its reason does not reach F1-F4:
- each tells a reader something false about their data today, in the direction that matters (more is
  sent, more is kept);
- Google reviews the live page at v0.4.2's tag against what the app does (roadmap `:1110`, ruling 39);
- an unverified app can add only 100 users, so verification is the only road to students.

Making F2, F3, F5 and F6 true is cheaper than rewording them: three small migrations, and for F2 and F3
the signed text (amendment D6) already says the code should delete.

**Recommendation.** Take it. Two of the Q-P9 rows have no release in the roadmap: C30 (F7) and C31 (F8).
Each needs one before v0.5.0's tag, or its sentences come off the page in the bump before it
(question 2).

## 2. What B2 carries

### D2. The full list

**Decision.** B2 is these items, in one PR, and nothing else.

**The privacy page, `site/privacy.html`:**
1. F1 corrected, and homework sites described by kind (D3).
2. Storage described without naming Windows, with Windows' paths labelled as Windows' (D4).
3. The coursework-logins sentences, worded to stay true under the relay as far as they honestly can (D5).
4. The Google section: how Calendar and Gmail data are accessed, used, stored and shared, under the
   Limited Use statement already published (D6).
5. F2 and F3: both made true by code, so their published sentences stay as they are (D7).
6. Ruling 20's agreement record (D9).
7. The conditional entry for the failed-route report, and the two sentences it qualifies (D10).
8. Knowlu's own mail, in whichever form the mail move's timing calls for (D15).
9. The dates: `Effective`, "This page is version" and `Last changed` all become [B2 DATE], the merge
   date (D18).

**The pilot-privacy page, `site/pilot-privacy.html`:** the homework-site logins by kind at `:52` (D3);
the failed-route qualifier at `:72` (D10). `:64`'s disconnect sentence stays as published: D7 makes it
true. `:68`'s "Blackboard" waits for B4, as the privacy page's does (roadmap `:686`).

**The terms, `site/terms.html`, as one terms version (D12):** sites by kind at `:52, :59, :69, :74`;
"about 3 days ahead" at `:78` and `:91`; the Windows line at `:109`; the dates at `:48` and `:139`.

**The app:**
- `PRIVACY_VERSION` and `TOS_VERSION` in `app/src/account.rs:24-25` become [B2 DATE]
  (`contract-engineer`).
- `PRIVACY_CHANGES` in `app/static/js/carried/reconsent.js:22-34` gets one key, [B2 DATE], with B2's
  lines (D17).
- The wizard's Google line, `app/static/js/wizard.js:27` (C17, D8).

**The cloud:**
- `TERMS_VERSION` in `cloud/supabase/functions/_shared/price_catalog.ts:94` becomes [B2 DATE]. CI ties
  it to `TOS_VERSION` (`price_catalog_test.ts:377-385`).
- Migration 1, C3, the consent sweep (D13).
- Migration 2, C4, the events and corrections sweep (D14).
- Migration 3, amendment D6 (D7): the Gmail disconnect deletes the account's `gmail_api` judgments, and a
  mailbox disconnect deletes the account's `forward` judgments.
- The calibration query leaves out Gmail, calendar and forwarded-mail judgments, as the training export
  already does (D6; `cloud/eval/calibration_query.sql`).

**The tests:** written first, as D17 lists.

**The documents:**
- the C21 console facts, recorded before the page publishes (D16);
- B2's ledger: every Q-P9 sentence and the release that makes it true (D1);
- `HANDOFF.md`'s privacy lines, and `docs/reference/app.md:232-234`, which still gives `PRIVACY_VERSION`
  as `2026-10-20` (it is `2026-11-21`, `app/src/account.rs:25`);
- `cloud/supabase/README.md:40-44`, which says the Gmail disconnect keeps the `gmail_api` judgments
  (Q9 (a)(ii)); migration 3 makes that false. Also `:104-105`, where `delete_mail_address` "purges every
  row that serves it", which is incomplete once it also deletes the account's `forward` judgments; and the
  README's only cron list (`:116-118`), which gains a line for `knowlu-consent-sweep` and
  `knowlu-events-sweep`.

**Not in B2:**
- C1, terms re-acceptance: its own PR, after B2 (D12).
- The code behind F7-F10, and C15.
- Bumps B3-B7.
- Blackboard described by kind: B4 (roadmap `:686`).
- The Mac's paths: B6 (`:688`).
- The site-wide footer "A desktop app for Windows and Mac" (`site/privacy.html:244`,
  `site/terms.html:148`), which is Quinn's line of 2026-11-19 (question 9).

**Reason.** The list is the roadmap's row (`:684`, `:1198`) less what Q-P9 already published, plus
F1-F4. It is one privacy change for the build, as a bump must be (roadmap `:677-678`), plus one terms
version.

### D3. Homework sites by kind (ruling 21), and F1

**Decision.** The privacy page stops naming zyBooks and VHL in what it says Knowlu does. It names "the
homework sites you connect" and says where they are listed. F1 is corrected in the same sentence.

| Where | Today | B2 | Tags |
|---|---|---|---|
| `:61` | "the replies from zyBooks and VHL, read for their assignment lists and not kept" | "the replies from the homework sites you connect, read for their assignment lists and not kept" | [NEW] wording of a [REWRITE] fact; [TRUE NOW] |
| `:118` | "When Knowlu judges a zyBooks or VHL assignment, a model is sent what kind of assignment it is … but never its title or its text; you still see every title in Knowlu and in your vault. When an email might be about one of them, its title and due date can still be among the course items the email is matched against." | "That includes the titles of the assignments Knowlu brings in from the homework sites you connect." | [REWRITE] (the rewrite's [TRUE NOW] variant, `2026-11-17-legal-pages-rewrite.md:479`), reworded by kind; [TRUE NOW] |
| `:84` | "Knowlu signs in to zyBooks and VHL from your PC" | D5 | — |
| `pilot-privacy.html:52` | "Logins for coursework sites like zyBooks are kept in your computer's own password storage, and our servers have nowhere to store a password." | "Logins for the homework sites you connect are kept in your computer's own password storage, and our servers have nowhere to store a password." | [NEW] wording of a [REWRITE] fact; [TRUE NOW] |

The sentence on syllabi in the same bullet stays. It is true (D11).

The pilot statement follows the policy here because it is the policy's short version: a named site in its
body would be the one place ruling 21 does not reach. Its pin forbids platform words and "Credential
Manager" in `<main>` (`engine/tests/site.rs:777-785`); the new wording passes it.

**Reason.**
- F1 understates what is sent.
- Wording by kind means a new homework site needs no bump. That is ruling 21's purpose.
- The sites stay named on knowlu.com's own list (`site/index.html:106-128`), as ruling 21 says.
- When C15 ships (v0.5.0), B7 brings back a sentence saying those items are judged without titles,
  worded by kind or naming the sites the code covers.

**Recommendation.** Take it. The panel says it plainly (D17): titles from homework sites are sent, as
every task's title is, and the earlier page was wrong to say they were not.

### D4. Storage without naming Windows (ruling 21)

**Decision.** Each storage sentence names the kind of place, and Windows' path follows in a parenthesis
that begins "on Windows". The heading *What stays on your machine* keeps its words, because two pins find
the section by that text (`engine/tests/site.rs:551, 592`).

| Where | Today | B2 | Tags |
|---|---|---|---|
| `:60` | "These things live on your PC and are yours." | "These things live on your computer and are yours." | [NEW]; [TRUE NOW] |
| `:63` | "the folder Knowlu makes at `%USERPROFILE%\Knowlu\`" | "the folder Knowlu makes in your home folder (on Windows, `%USERPROFILE%\Knowlu\`)" | [NEW]; [TRUE NOW] |
| `:64` | "App data — `%LOCALAPPDATA%\knowlu\`:" | "App data — a folder Knowlu keeps for itself on this computer (on Windows, `%LOCALAPPDATA%\knowlu\`):" | [NEW]; [TRUE NOW] |
| `:66` | "Windows encrypts its sign-in cookies for your Windows account, but the pages and mail …" | "on Windows, its sign-in cookies are encrypted for your Windows account, but the pages and mail …" | [NEW]; [TRUE NOW]. The pinned bullet before it (`site.rs:590`) and the cache clause (`site.rs:293`) are unchanged |
| `:80` | "the name Windows gives the computer it was made on" | "the name of the computer it was made on, as its operating system reports it" | [NEW]; [TRUE NOW]. Pin `site.rs:225` moves |
| `:106` | "your Windows build" | "your operating system's version" | [NEW]; [TRUE NOW] |
| `:217` | "your coursework logins in Credential Manager" | "your coursework logins in the credential store" | [NEW]; [TRUE NOW] |
| `:227` | "Your Knowlu sign-in lives in Windows Credential Manager, not in a file;" | "Your Knowlu sign-in lives in your operating system's credential store (on Windows, Windows Credential Manager), not in a file;" | [NEW]; [TRUE NOW]. Pin `site.rs:386` moves |
| `:65`, `:84` | Credential Manager | D5 | — |

`state\journal\` (`:63`) is a folder inside the vault and keeps its spelling. B6 settles each system's
separator when it adds the Mac's paths.

**Reason.**
- Ruling 21's wording keeps the page right on a second system without a sentence being rewritten.
- The parentheses keep today's facts exact for the one system that ships.
- Nothing here claims a Mac exists, so the unsigned draft A is not pre-empted (roadmap `:1134`).

**Recommendation.** Take it.

### D5. Coursework logins by kind, worded for the relay

**Decision.** The logins bullet (`:65`) and the logins entry (`:84`) describe homework-site logins by
kind. The password half is worded so that it stays true under the relay, but the page half is not:
under the relay more than one page goes to the server. So B3 shrinks but does not vanish.

`:65` becomes: "**Coursework logins** — the logins you save for the homework sites you connect, in your
operating system's credential store (on Windows, Windows Credential Manager, under
`knowlu/<profile>/<source>`). Never in the vault, never in a backup, never in a log, and never on our
servers." The first clause and the parenthesis are [NEW]; the rest is [REWRITE]. [TRUE NOW].

`:84` becomes these six sentences:

| # | Sentence | Tags | Under the relay (C5, `docs/specs/2026-09-17-c5-relay-fetch-design.md:353-362`) |
|---|---|---|---|
| a | "**On your computer only, in your operating system's credential store, never on our servers.**" | [NEW] wording of [REWRITE]; [TRUE NOW] | still true |
| b | "Knowlu signs in to each homework site you connect from your computer, as you; knowlu.com lists the sites it can read, and marks the ones still to come." | [NEW]; [TRUE NOW]: the site's list names the sites read today and marks twelve more "Coming" (`site/index.html:106-119`). The roadmap's wording, "the app and knowlu.com list the ones it can read" (`:684`), is not used: read literally it is false while the list carries sites Knowlu cannot read, and this spec did not confirm an in-app list | still true |
| c | "Your password is filled in on your computer and sent only to that site's own sign-in, never to us and never anywhere else." | [NEW]; [TRUE NOW] | still true: the engine's host table refuses any other host (C5-D2, C5-D3) |
| d | "The site's reply with your assignments, which is its own record in its own format, is sent to our server, without the site's sign-in cookies." | [REWRITE], with a [NEW] last clause; [TRUE NOW] | **no longer complete**: every page of the sequence reaches the server |
| e | "The server reads the assignment list out of it so that one parser can serve everyone, sends the list back to your computer, and keeps none of the reply." | [REWRITE]; [TRUE NOW] | true, if it says "them" |
| f | "There is no column in our database for a password." | [REWRITE]; [TRUE NOW] | still true |

**unverified:**
- "only to that site's own sign-in" for VHL, whose sign-in is a CAS form. Check: the hosts
  `engine/src/vhl.rs` posts to all belong to VHL.
- "without the site's sign-in cookies" today. Check: what `engine/src/coursework.rs` sends to
  `ingest-coursework` is the reply body, with no cookie or header from the site.
If either fails, that clause is dropped, not reworded.

**What is left for B3:**
- sentence d says the server composes each request and reads each page of the sequence;
- e says "them";
- one line under *What stays on your machine* says the sites' sign-in cookies, and any token a site
  issues, stay on the computer (C5-D4, C5-D5).

Without B2's wording, B3 would rewrite the whole entry.

**Reason.** Sentence d could be made to cover both today and the relay only by saying a page "may be
sent". A policy should say what happens, so this spec does not propose it.

**Recommendation.** Take the six sentences, and let B3 be the short change above (question 4).

## 3. Google, the decision records, the wizard, the agreement record, the failed-route report

### D6. The Google wording Google's verification asks for

**What Google asks** (roadmap `:1110`): the policy, on the verified domain, says how Google user data
is accessed, used, stored and shared, and carries a Limited Use statement that also bars training
models. The submission is the read-only Calendar permission, at v0.4.2's tag, against the live page.

**What the page already has.**
- The Limited Use statement in Google's own words (`privacy.html:155`).
- Sharing, for both Calendar and Gmail (`:158`).
- Use and storage for Gmail only (`:157, :162`).

**What it lacks.**
- How Calendar data is accessed, used and stored.
- Use and the no-training rule for Calendar: `:157` and `:160` speak only of Gmail.
- A section heading that names Calendar.

**Decision.** The section gains these, in this order. Everything not listed stays as published
([REWRITE]).

| Where | Sentence | Tags |
|---|---|---|
| `:152` heading | "Google Calendar and Gmail" (was "Gmail"). `section_html` splits on `"{heading}</h2>"` (`engine/tests/site.rs:513-516`), so the pin that reads the section as "Gmail" (`:691`) still finds it | [NEW] |
| after `:153` | "If you connect Google Calendar, Knowlu asks Google only for permission to read: it cannot add, change or delete anything in your calendar." | [NEW]; [TRUE NOW] under either permission the roadmap still weighs (`:1111`): today's `calendar.readonly` (`cloud/supabase/functions/_shared/google_scopes.ts:5`) and the events-only read are both read-only, and the function has read methods only (`ingest-calendar/handler.ts:71-75`) |
| next | "When Knowlu runs, our server reads from Google the list of your calendars, the events of the next 28 days on your main calendar and, to find your repeating events, the events of the same days on up to nine other calendars you own. It sends your computer the main calendar's events and the repeating events it found, and keeps none of them: they are read and passed on, never stored or logged." | [NEW]; [TRUE NOW]. The events path reads the primary calendar from now to 28 days ahead (`ingest-calendar/index.ts:93-97`; `handler.ts:22, 397-398`). The series path reads the calendar list (`handler.ts:275`), then the primary calendar and the owned, not hidden ones, ten at most (`:153, 201-208`), from one day back (`:152, 333`) to the same end, and sends only the series it reduces them to (`:293-311`). "Never stored or logged": `handler.ts:14-17, 71-75`; the member-list pin `handler_test.ts:816`; the only log line is an exception's class name (`:343`) |
| next | "On your computer, the events become part of your day in Knowlu, and the repeating ones are what Knowlu's questions about your classes and other commitments are built from. Those questions, and the list they come from, stay on this computer." | [NEW], restating `:63`; [TRUE NOW] |
| next | "What our server keeps from your calendar is the judgment record described under *Judgments*: for an event Knowlu judged, the first three words of its title, its organizer and its series, until you delete your account. The commitments you confirm are kept with the rest of your vault." | [NEW], restating `:104` and `:63`; [TRUE NOW]. The vault clause follows F7 |
| before `:154` | "If you connect Gmail, Knowlu asks Google for permission to read your mail and nothing else: it cannot send, change or delete a message." | [NEW]; [TRUE NOW] (`google_scopes.ts:6`) |
| `:157` | "Data from Google is used for two things and nothing else: your calendar's events, to show your day and to ask which events are your classes and commitments; and your mail, to find the obligations in your own inbox and propose them as tasks inside Knowlu, where you approve or decline each one." | [NEW], extending [REWRITE]; [TRUE NOW] |
| `:159` | "your mail" becomes "your mail or your calendar" | [NEW]; [TRUE NOW] |
| `:160` | "Neither is ever used to train or improve a model beyond the rules Knowlu learns for your own account." The Gmail-rows sentence after it ("Rows that came from Gmail are flagged as such and are excluded from anything that would pool them with another person's") stays | [NEW]; [TRUE WITH B2] for both, through the calibration change below |
| `:164` | D16, item 8 | — |

**If the Calendar permission changes.** The permission sentence holds under either choice. If
`cloud-engineer`'s check (roadmap `:1111`) moves to the events-only read and that read cannot list
calendars (**unverified**; the roadmap leaves it open), the function changes, and the page then says more
is read than is. That is the safe direction, corrected by a smaller change; D16 item 8 records the
permission that is live on the day of the tag.

**Calendar pooling: settled, with one code change (question 5).** Limited Use bars generalized model
training on Calendar data as on Gmail data.
- **The training export** has left out every `events` row since `20260916000100_provider_swap.sql:50-61`,
  for this reason; its latest definition leaves out `gmail_api`, `events` and `forward`
  (`20261002000200_mail.sql:217-225`), pinned at `migrations_test.ts:1395`. An event judgment's origin is
  `events` (`cloud/supabase/functions/judge-event/index.ts:3, 10`).
- **Rule promotion** groups by account and writes account rules only
  (`20260911000500_rule_promotion_fix.sql:170-178`; `20261002000200_mail.sql:284-305`), so it pools
  nothing.
- **The calibration query does pool.** `cloud/eval/calibration_query.sql:50-77` reads every account's
  tier-3 answered judgments, of every origin, and leaves out only email label rows on the corrections
  side (`:39-43, :70`). It is run by hand and has never had real rows to run on (`:5-7`;
  `cloud/eval/calibration_cli.ts:7-10`), but as written it would pool Calendar judgments, Gmail
  judgments and forwarded-mail judgments, against `:160`'s Gmail sentence and `:192`'s "never pooled with
  another person's".
- **Decision.** B2 adds one clause to that query's `where`: `and j.origin not in ('gmail_api', 'events',
  'forward')`, the training export's three, and the clause joins the pinned list at
  `cloud/eval/calibration_cli_test.ts:152-165` (`cloud-engineer`, T2). Calibration across accounts then
  covers task judgments only; event and email calibration would have to run per account. No CI gate reads
  `cloud/eval/` changes as an eval trigger (`.github/workflows/ci.yml:244-253`).
- **The two ten-account views** (`20260910000400_telemetry.sql:54-79`) count events and corrections by
  view, note kind and field, with no content, and feed no model. This spec reads them as outside "train or
  improve a model", and adds the question to the lawyer's list (roadmap `:1113`).

**Hosts, unverified.** That Calendar goes to CoreWeave and Gmail to DeepInfra (`:158`). Check: the `event`
and `email` rows of the latest model-pin migration.

**Reason.** These are the four verbs Google names, said for both permissions, in the page's own plain
style. The Limited Use sentence stays verbatim because it is Google's required text.

**Recommendation.** Take it, with the calibration clause. Run the hosts check before the PR leaves draft.

### D7. The decision records on disconnect (F2, F3)

**The ruling.** Signed pilot amendment D6 (`docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md:67-72`,
Quinn's Q-P4, 2026-11-21) says: disconnecting Gmail deletes the account's `gmail_api` rows; forwarded rows
gain an `address_id` from now on and disconnecting a mailbox deletes its rows; and "older forwarded rows that
cannot be tied to a mailbox are deleted when any mailbox is disconnected". It **supersedes Q9 (a)(ii)**
(Quinn, 2026-09-29: the `gmail_api` judgments are kept), which
`20260929000200_gmail_disconnect_purge.sql:12-13` records, `migrations_test.ts:1510-1515` pins and
`cloud/supabase/README.md:40-44` repeats. No `forward` row carries a mailbox id today
(`20261002000200_mail.sql:207-209`), so every forwarded row is an "older row" under D6, and D6's rule for
those rows needs no new column.

**Decision.** Migration 3 builds D6 as far as today's schema allows. The page's sentences stay as
published (`:104`, `:154`, `:179`, `:198`, `:199`, `:204`; `pilot-privacy.html:64`), now [TRUE WITH B2].
- **Gmail.** Migration 3 redefines `delete_google_grant(p_account uuid)` with the body of
  `20260929000200_gmail_disconnect_purge.sql:24-41` and one more statement:
  `delete from judgments where account_id = p_account and origin = 'gmail_api';`. Same signature,
  `security definer`, `set search_path = public, vault, extensions`, and `:43-44`'s revoke and grant
  re-issued. Account deletion already calls it (`:16-18`).
- **Forwarded mail.** Migration 3 redefines `delete_mail_address(p_address uuid)` with the body of
  `20261002000200_mail.sql:377-385` and two more steps:
  - at the start, it reads the mailbox's `account_id` from `mail_addresses` into a local variable;
  - after the six child-table deletes and before the mailbox row's delete, it deletes that account's
    `judgments` rows whose `origin` is `forward`.
  Same signature, `security definer`, `set search_path = public, extensions`, and `mail.sql:387-388`'s
  revoke and grant re-issued. A mailbox id that does not exist reads a null account and deletes no
  judgment. Both callers reach it: `DELETE /mail/addresses/<id>` (`functions/mail/store.ts:207`) and the
  account purge (`functions/account/index.ts:60, 112`).
- **What else the deletes reach.** Each `judgments` delete cascades into `rule_evidence`
  (`20260911000100_judgment_service.sql:140`): the rules learned from Gmail stay, and lose their evidence
  rows, the cost D6 accepted ("the rules lose their history"). Forwarded rows have no evidence, because
  promotion passes over them (`mail.sql:281, 299`). `gmail_queue.judgment_id` and
  `mail_claims.judgment_id` are `on delete set null` (`20260911000200_google.sql:54`; `mail.sql:175`).
  The Gmail queue rows go in the same function anyway. A second mailbox's undelivered claims keep their
  text and lose their judgment link, which `mail-pull` already carries as nullable
  (`functions/mail-pull/store.ts:76`). `corrections.judgment_id` has no foreign key
  (`judgment_service.sql:101`) and is untouched.
- **Two mailboxes on one account.** Disconnecting either deletes every forwarded decision record of the
  account. D6 accepts it ("deleted when any mailbox is disconnected"); the page's "that mailbox" says less
  is deleted than is, which is the safe direction.
- **When C33 ships** `address_id` (D6's "from now on"), the forwarded delete becomes "this mailbox's rows,
  and rows with no mailbox". B2's ledger carries that for C33.

**Reason.**
- Amendment D6 is Quinn's latest signed ruling on this, and with it each half costs one statement.
- Rewording the page to the code, as the first draft proposed, would have published, and asked every account
  to accept, a weaker promise than Quinn signed.
- Gmail data is what Google reviews at v0.4.2's tag.

**Recommendation.** Take it, and give C33's `address_id` a release (question 3). If Quinn declines
migration 3 at the checkpoint, the page is worded to the code instead, and the pins at
`engine/tests/site.rs:458-472`, `:612-650` and `:715-719` move with it.

### D8. The wizard's Google line (C17)

**Decision.** `app/static/js/wizard.js:27` becomes: "Knowlu asks Google for your email address, your
name and a link to your profile picture, and nothing else. Your calendar and your mail are separate
permissions, asked for later, and you can say no to both." This is the page's three things (`:153`)
([REWRITE] fact, [NEW] app wording; [TRUE NOW]). A new pin in `app/tests/ui_wizard.rs` holds the
wizard's line to the same three things.

**unverified:** that sign-in asks Google for exactly those three things. The app's sign-in URL carries no
scope parameter (`app/src/account.rs:288-293` builds `/authorize?provider=google&redirect_to=…&code_challenge=…`),
so the scopes are whatever production's Supabase Auth asks Google for. Check: the Google provider's
settings in production Supabase Auth, against the OAuth consent screen's scope list (D16, item 8).

**Recommendation.** Take it.

### D9. The agreement record (ruling 20)

**Decision.** `:78`'s last sentence (its sixth) becomes: "We also keep a record of the agreement itself — that
you agreed to a subscription that renews, the price, the version of the terms, the moment, and the IP
address it came from — because California requires a subscription seller to be able to show what the
customer agreed to." It is [NEW] wording of ruling 20, and [TRUE NOW]: the row is kind `auto_renew`,
`version`, `price_cents`, `ip` and `accepted_at` (`billing-checkout/handler.ts:347-355`).

The fifth sentence's "which plan you are on" stays: it is about the subscription, not the agreement record,
and `entitlements` has a `plan` column (`20260910000100_accounts.sql:27`) that the webhook writes
(`functions/stripe-webhook/index.ts:64`).

**Recommendation.** Take it.

### D10. The failed-route report, in the conditional form (ruling 44)

**Decision.** A new entry follows *Diagnostic logs* (`:105-106`):

> **When a source cannot be read.** Knowlu does not send this report in this version. When it does,
> each time a run cannot read one of your sources, the app tells our server which site it was, which
> of Knowlu's ways of reading it failed, what kind of failure it was from a short fixed list (such as
> a refused sign-in or a page that was not found), the app's build and the time. It never sends what
> was on the page, a title, a class, a grade, a link, an address or a login. The report is kept with your
> account, so that Knowlu can tell one student's problem from a site that is down for everyone. It is
> deleted with your account, and in any case no later than the interaction events above.

[NEW]; [CONDITIONAL] (v0.4.5; roadmap `:958-986`). The never-sent list is the roadmap's (`:964`: "No
title, class, score, link, address, page text or login").

Two sentences it would otherwise contradict are qualified, also [NEW] and [CONDITIONAL]:
- `:60`: "app data leaves only in an issue report you choose to send" gains ", and in the reports of
  a source Knowlu could not read, described under *What we collect*".
- `pilot-privacy.html:72`: after "Error logs reach us only when you send a report, and you see it
  first", it adds "; a later version will also tell us, with none of your content, when a site could
  not be read".

**What this binds v0.4.5 to** (B2's ledger carries these as v0.4.5's must-not-break):
- the report's fields stay inside the entry: tokens only, keyed to the account;
- the report is deleted with the account;
- it is kept no longer than C4 keeps events: its table is either swept by D14's job or gets a job of
  its own;
- v0.4.5 removes the sentence "Knowlu does not send this report in this version." With nothing new
  named, the page's rule makes that a smaller change, a new `Last changed` date and no re-ask (`:235`).
  It still rides v0.4.5's tag.

**Reason.**
- The report is a new kind of collection. Published in B2, it is asked for with B2's panel, so v0.4.5
  needs no bump.
- The page's own syllabus parenthesis (`:68`) promises "the app will say when it does". This entry
  does not, so v0.4.5 owes no in-app notice.

**Recommendation.** Take it.

### D11. The drafter checks

1. **Syllabi.** The page carries the syllabus spec's items 2, 3 and 5 (`privacy.html:68, 118, 119`;
   `docs/specs/2026-10-05-syllabus-class-times-design.md:954-973`) and the parenthesis "Knowlu does
   not read syllabi in this version" (`:68`, pinned `site.rs:328`). The page's own rule makes reading
   syllabi "never a smaller change" (`:235`, pinned `site.rs:337`). So the syllabus release must move
   the version and re-ask whatever B2 says, and carrying items 1, 4 and 6 early saves nothing.
   **Decision:** B2 adds no syllabus text. The syllabus release brings its own bump, or rides B4 if it
   ships with it. This reverses the roadmap's recommendation (`:694-697`), so it is question 6.
2. **Older and missed mail in Microsoft 365** (v0.4.21). `:188` says Knowlu does not yet bring in older
   mail, or mail that arrived while forwarding was off (pinned `site.rs:309`). **Decision:** B2 keeps that
   sentence and adds after it: "When a later version does, it will read older mail, from up to about four
   months before you set it up, and mail that did not reach Knowlu while forwarding was off, through
   Outlook's own services on this computer with the saved sign-in, and upload it from this computer to
   Knowlu, where it is read and kept like forwarded mail; nothing in the mailbox is sent or deleted."
   [NEW], from `docs/specs/2026-10-10-m365-backfill-redesign.md:107, 369, 411-415` (the spec's "older or
   missed mail"); [CONDITIONAL]. How far back the missed-mail read looks (three days, or a lapse's window,
   `:369`) is v0.4.21's to state; it names no new category, company or use, so it rides v0.4.21 as a
   smaller change, with the spec's table row and the dropped "not yet".
3. **A judged "type" field** (v0.4.19). It is a closed list (roadmap `:1760-1762`), judged from what is
   already sent (`:118`). It is recorded as "which fields the judgment set and to what" (`:104`) and
   corrected under "a field a judgment set" (`:102`). **Decision:** no text. [TRUE NOW] as worded.
4. **The Link lines.** Published on 2026-11-21 (`:78, :127`; terms "Sold through Link", pinned
   `site.rs:888`). The only line still owed is ruling 20's (D9).

## 4. The terms

### D12. One terms version: sites by kind, the Windows line, "about 3 days ahead"

**SA-05's scope, corrected.** `site/terms.html:16` is the `og:title` meta tag, not a sentence about
Windows. The terms' only Windows word is `:109`'s "it can start with Windows". The sites are named at
`:52` (Blackboard), `:59`, `:69` and `:74`. M-02's terms half is therefore `:109` alone; its privacy
half is D4.

**Decision: the sentences.** All are [NEW] and [TRUE NOW] unless marked otherwise.

| Where | Today | B2 |
|---|---|---|
| `:52` | "the coursework sites you connect, your grades on Blackboard and, at schools Knowlu supports, your class schedule" | "the homework sites you connect, your grades from your school's course site where Knowlu supports it and, at schools Knowlu supports, your class schedule" |
| `:59` | "Knowlu is not affiliated with, endorsed by or sponsored by Blackboard, zyBooks, Vista Higher Learning (VHL), Google, Microsoft or any school. Their names appear here only to say which services Knowlu works with." | "Knowlu is not affiliated with, endorsed by or sponsored by any school, any course or homework site, Google or Microsoft. Where Knowlu or knowlu.com names one, it is only to say which services Knowlu works with." |
| `:69` | "(your school's sign-in, Blackboard, zyBooks, VHL, and your registrar where Knowlu supports it): … use the zyBooks and VHL logins you saved on this computer; or use the kept Blackboard sign-in you allowed." | "(your school's sign-in, your school's course site, the homework sites you connect, and your registrar where Knowlu supports it): … use the homework-site logins you saved on this computer; or use the kept course-site sign-in you allowed." |
| `:74` | "Your school, Blackboard, zyBooks, VHL, Google and Microsoft each have their own rules" | "Your school, its course site, each homework site, Google and Microsoft each have their own rules" |
| `:74` | "zyBooks' and VHL's own terms restrict automated access to their sites; read them before you connect either. Knowlu signs in to them as you, from your computer, with credentials that never leave it," | "Some homework sites' own terms restrict automated access to them; read a site's terms before you connect it. Knowlu signs in to a homework site as you, from your computer, with a password that goes from your computer to that site and nowhere else," |
| `:78` | "we email you at least 3 days before the first charge" | "we email you about 3 days before the first charge" |
| `:91` | "Before the first charge after your trial, at least 3 days ahead:" | "Before the first charge after your trial, about 3 days ahead:" |
| `:109` | "it can start with Windows; you can turn that off in Settings" | "it can start when you sign in to your computer; you can turn that off in Settings" |
| `:48`, `:139` | 2026-11-21 | [B2 DATE] |

Notes on the table:
- **`:74`, the password clause.** "credentials that never leave it" is false as written: the password
  goes to the site. The new clause says what happens.
- **`:74`, the access warning.** Wording it by kind makes it less specific. It goes on the lawyer's
  list (roadmap `:1113`).
- **`:78`, `:91`.** Quinn's 2026-11-30 instruction (`HANDOFF.md:121-126`).

**Decision: the version tie.** Three values move together, in this PR, to [B2 DATE], the merge date
(UTC; the restamp rule is in D18):
- `TOS_VERSION` (`app/src/account.rs:24`);
- the terms page's "Effective" and "These terms are version" (`site/terms.html:48`, pinned
  `app/tests/ui_wizard.rs:307-316`);
- `TERMS_VERSION` (`cloud/supabase/functions/_shared/price_catalog.ts:94`, tied by
  `price_catalog_test.ts:377-385`).

A later date would stop sign-ups, because the account function refuses a version later than tomorrow
(`docs/reference/price-change.md:68-70`). `termsProblems` checks the figures, the version lines and
the 7-30-day bounds, and does not read "3 days", so D17 adds that pin.

**Decision: the order.**
1. The tag deploys `site/` with both pages (`release.yml:294-298`).
2. Then the three billing functions go to production from the tag's commit, all three together
   (`billing-checkout`, `stripe-webhook`, `billing-jobs`; `docs/reference/price-change.md:97-106`).
   Page first: "A deploy without the page would record a terms version nobody can read"
   (`:138-141`).
3. If the site deploy fails, the functions wait.

**The guard deploys the same three functions** (the second-subscription guard,
`docs/specs/2026-12-01-second-subscription-guard-design.md`, worktree `v042-guard-note`, §7 "Deploy three
functions together"). All three import `_shared/price_catalog.ts` (`billing-checkout/index.ts:4`,
`stripe-webhook/index.ts:3`, `billing-jobs/index.ts:3`), and `billing-checkout` offers and records its
`TERMS_VERSION` (`billing-checkout/handler.ts:291, 352`). So:
- **None of the three goes to production from `main` between B2's merge and step 1**, the guard's deploy
  included: `main` then carries [B2 DATE], and checkout would record a terms version nobody can read. The
  guard goes to production on its own only from a `main` commit before B2's merge (guard question 6).
- **A guard that has merged but not gone to production** goes with step 2, because the tag's commit
  contains it. Its production proof (guard question 4) runs after step 2.

**Decision: C1, and who is asked about the terms.**
- **B2 merges first and C1 second**, as two PRs that are never open side by side. C1 branches from
  `main` after B2's merge.
- **Files.** Both edit `account.rs` and `reconsent.js`. C1 also edits the account function. B2 does
  not, because D13 puts the closing date in the database, so the shared set is two of the roadmap's
  three files (`:1202-1207`).
- **What B2 needs from C1:** nothing in code. It needs one fact, twice: production holds no account that
  is not Quinn's.
  - Without C1, nothing in the app asks an existing account to accept a new terms version.
  - A terms version that can reach a second person waits for C1 (roadmap `:702-703, :1205`; the rewrite
    `:797`), and the terms promise a re-ask before a material change applies (`site/terms.html:137`).
  - v0.4.1 can be downloaded today, so a stranger can make a production account at any moment, between
    the merge and the tag included.
  - **Count (a), before the merge.** The main session runs a read-only count of production's accounts
    (and reads each one's `privacy_version`, D18). If an account that is not Quinn's exists and C1 is
    not in the same tag, the terms half leaves the PR before merge: `site/terms.html`, `TOS_VERSION`,
    `TERMS_VERSION` and the terms pins all stay as they are.
  - **Count (b), immediately before the tag.** The same count again. If it finds an account that is not
    Quinn's and C1 is not in the tag, the tag waits until one of two PRs merges first: C1, or the
    **terms revert** (T7): a named PR that puts `site/terms.html`, `TOS_VERSION` (`account.rs:24`),
    `TERMS_VERSION` (`price_catalog.ts:94`) and the terms pins in `engine/tests/site.rs` back to
    2026-11-21, by `contract-engineer` and read by `contract-reviewer`.
  - **The window left.** An account made in the minutes between count (b) and the tag's deploy, or by a
    v0.4.1 install that has not yet updated after the tag, records 2026-11-21 terms and is C1's to
    re-ask. That is why C1 follows B2 as closely as the roadmap allows (`:1206-1207`).
- **What C1 needs from B2:** `TOS_VERSION` already at [B2 DATE], so C1's first ask is for B2's terms.
- **Quinn's two accounts.** Their acceptance of [B2 DATE] is recorded the way v0.4.1's step 12
  recorded 2026-11-21 (`HANDOFF.md:94-96`): a `tos` consent row and `tos_version`, by Quinn in the SQL
  editor, read back. If C1 rides the same tag and Quinn takes C1's question 2, Quinn accepts in the app
  instead. The hand-recording and its read after the tag fall away, and count (b) becomes c1 D6's notice
  count (`docs/specs/2026-12-01-v042-terms-reacceptance-design.md`, worktree `v042-c1-spec`, D9 "Same tag").
- **The 14 days' notice.** The terms promise it before a change (`site/terms.html:137`). It is given by
  hand, because C2 is not built. With only Quinn's accounts, that notice is to Quinn. The change is
  material (c1 question 1), so the notice is owed whether or not C1 rides the tag. It is a step in §8's
  Order, under step 5: after T3's terms text is final, and at least 14 days before the tag (c1 D6).

**Decision: what the terms may say about Windows while draft A is unsigned** (roadmap `:1134`).
- They may say "a desktop app", and describe what the app does in words that fit any system ("when you
  sign in to your computer").
- They may not name macOS, promise a Mac app, or describe Mac behaviour. "The app is Windows-only"
  holds until draft A is signed (`HANDOFF.md:147-154`).
- The footer's "A desktop app for Windows and Mac" is site chrome Quinn chose, not a term. It is
  question 9.

**Reason.**
- Rulings 21 and SA-05 ask for one terms version, and HANDOFF names this change as the next one.
- Putting all of it in one version spends one terms change, not three.

**Recommendation.** Take it, with the two production counts as gates on the terms half only.

## 5. The retention jobs, as migrations

Both follow the pattern already on production: a daily `pg_cron` delete, like the tombstone sweep
(`20260910000300_deletion.sql:12-16`) and the issue sweep (`20260910000500_issues.sql:22-26`). The
page's sentences at `:202` and `:203` stay word for word. B2 makes them true: [TRUE WITH B2].

### D13. C3: consent records deleted 3 years after the account is

**Today.**
- `consents` has no closing date (`20260910000100_accounts.sql:36-45`).
- Deleting an account PATCHes each row to `account_id: null, ip: null` (`account/index.ts:119`).
- The foreign key is `on delete set null` (`20260910000100_accounts.sql:38`).
- The account function's test pins "stripped, never deleted": no `restDelete` on `consents`
  (`account/handler_test.ts:807-822`).

**Decision.** One migration, in this order:
1. **A column.** `consents.closed_at timestamptz`, nullable: the moment the row lost its account.
2. **A trigger.** `before update of account_id on public.consents`, for each row:
   - when the account id goes from a value to null, `closed_at` is set to `now()` (kept if the update
     already gives one);
   - when the account id is set, `closed_at` is set to null.
   Its function is `security invoker` with a pinned `search_path`, touches no other table, and has
   EXECUTE revoked from `public, anon, authenticated`: the RLS suite's F2 check fails on any function a
   client role may run (`cloud/supabase/tests/05_functions_test.sql:66-79`; `09_self_test_test.sql` is
   the self-test that shows the check can fail). The precedent for revoking a `security invoker` trigger
   function is `20261111000100_client_table_rights.sql:19-20`.
   - **The RLS suite's C9.** Every non-internal trigger on a probed relation must be in the unmask set
     (row-level, AFTER) or on the stamp-only allowlist (`cloud/supabase/tests/01_coverage_test.sql:207-229`,
     mirrored at `09_self_test_test.sql:888-897`), and `public.consents` is a probed relation
     (`_matrix.psql:56`). This trigger is BEFORE, so T2 adds it to `tests.stamp_only` in
     `cloud/supabase/tests/_setup.psql:210-219`: relation, trigger name, function, and the `md5` of the
     function's body as written between its `$$` markers, in the same commit as the migration. It fits the
     list's meaning: it sets a column on the row being written and touches no other table.
   - The RLS fixture's insert into `consents` always carries an account id (`_setup.psql:533-535`), so the
     check in step 4 cannot break the probes.
3. **The backfill.** Every row with no account and no `closed_at` gets the tombstone's `deleted_at`
   where `deleted_accounts.email_hash = consents.subject_hash`, and the migration's own time
   otherwise. The two hashes match: both are `sha256Hex` of the account's address, which lower-cases
   it (the tombstone at `account/handler.ts:180` through `hashEmail`, `account/index.ts:196`; consents
   at `account/index.ts:220-222`).
4. **A check.** `(account_id is null) = (closed_at is not null)`: a row has a closing date exactly when
   it has no account. It is added after the backfill, so it validates every existing row.
5. **The job.** `knowlu-consent-sweep`, daily, at a minute no other nightly job uses. Its command is
   exactly:
   `delete from public.consents c where c.account_id is null and c.closed_at < now() - interval '3 years'
   and not exists (select 1 from public.accounts a where encode(extensions.digest(lower(a.email),
   'sha256'), 'hex') = c.subject_hash);`
   The hash is the one sign-up has always written (`20260910000100_accounts.sql:135`; `sha256Hex`
   lower-cases the same way, `account/index.ts:220-222`).

**What it deletes, and when.** A consent row whose account was deleted more than 3 years ago, in the
first daily run after that, unless an account with the same address exists, and nothing else.
Production's oldest detached rows date from v0.4.1's pricing proof (`HANDOFF.md:91-93`), so the job
deletes nothing before late 2029. The tests prove it works now.

**What it must never delete.**
- **A row of a live account.** The delete names `account_id is null`, and the check makes a closing
  date impossible on a row that has one.
- **A row of an account whose deletion failed half-way.** The purge detaches the consent rows
  (`account/index.ts:119`) before it deletes the other tables and the account row (`:120-157`). A purge
  that fails after `:119` leaves a live account whose rows are detached and stamped. The sweep's
  `not exists` clause skips any row whose address hash matches an existing account, so those rows stay
  while the account lives, and a retried deletion stamps nothing new (the rows are already detached).
  - The cost: a person who deletes an account and signs up again with the same address keeps the old
    account's rows for as long as the new account exists, even past 3 years from the first deletion;
    they go in the first run after both conditions end. That is longer, never shorter (question 11).
  - If C20 ever replaces the address hash with a keyed hash (rewrite `:850`), the sweep's clause must
    compute the same hash. B2's ledger carries that for C20.
- **A row early.** The backfill dates a row with no tombstone from the migration, which is later than
  the real deletion, so it is kept longer, never shorter. A row whose address was deleted twice takes
  the later date, because the tombstone is upserted per address (`account/index.ts:160-161`), so again
  never early.
- **A tombstone.** The job deletes from one table; it only reads `accounts`.

**Why a trigger and not a change to the purge.**
- The trigger stamps the date on every path that detaches a row: the purge's PATCH, the foreign key's
  `set null`, or a deletion by hand in the SQL editor.
- The account function stays untouched, so its "never deleted" pin stands, and B2 shares two files
  with C1, not three (D12).
- **unverified:** that a foreign-key `set null` fires a `before update of account_id` trigger on the
  referencing table. pgTAP case P2 below proves it before anything depends on it. If it does not, the
  trigger drops the column list (`before update`) and P2 runs again.

**unverified:**
- **The export.** It reads `consents` with `select=*` (`account/index.ts:172`), so it gains
  `closed_at`, which is null on every row a live account can export. Check: no export test pins
  consents' columns.

**Before the push to production** (the main session; read-only, counts only):
- the number of rows with no account;
- how many of them match a tombstone.

### D14. C4: events and corrections deleted after 2 years

**Decision.** One migration:
- an index on `telemetry_events (received_at)` and one on `corrections (received_at)`;
- the job `knowlu-events-sweep`, daily, at its own minute. It deletes from those two tables, and
  nothing else, every row with `received_at < now() - interval '2 years'`.

**Why `received_at`, not `ts`.**
- `received_at` is set by the server (`20260910000400_telemetry.sql:18, 40`).
- `ts` is the client's, and the function does not range-check it (`telemetry/handler.ts:77, 86-88`). A
  row stamped in the future would never age out, and one stamped in the past would go early.
- The page says "2 years after they were recorded", and recorded is received.

**What it must not break.**
- **Rule promotion.** It reads judgments and corrections over the last 60 days
  (`20260911000500_rule_promotion_fix.sql:165, 191`; `20261002000200_mail.sql:282, 298`).
- **The two ten-account views** (`20260910000400_telemetry.sql:54-79`). They lose rows older than two
  years, as the page promises.
- **unverified:** that nothing in `cloud/eval/` needs corrections older than two years. Check:
  `cloud/eval/` reads of `corrections`.

**What later releases must do with it** (B2's ledger):
- v0.4.5's failed-route table joins this job or gets its own at no more than two years (D10);
- C16's two answers, "kept and deleted like the interaction events" (`privacy.html:96`), join it in
  v0.5.0.

### Migration 3: amendment D6's decision-record deletes

Two `create or replace function` statements, as D7 specifies: `delete_google_grant(p_account uuid)` and
`delete_mail_address(p_address uuid)`, each with its old body, its added statement(s), its `security
definer`, its pinned `search_path`, and its revoke and grant re-issued. Its header comment cites
amendment D6 and says it supersedes Q9 (a)(ii).

### Rules for all three migrations

- **Forward-only, and never edited once on staging.** A migration applied to staging (D19 step 1) is
  never edited: a review fix is a new migration, or staging's database is rebuilt from `main` plus the PR.
- **Never the word "models".** CI runs the paid eval gate for any changed migration whose text, comments
  included, matches `\bmodels\b` (`.github/workflows/ci.yml:248-253`; the house pin at
  `migrations_test.ts:3893-3898`). B2's three migrations never carry the word, so the gate does not run
  for a change that asks no model anything.

### The migrations' tests (written first, by `cloud-engineer`)

**In `cloud/supabase/migrations/migrations_test.ts`** (text-level, runs in CI's `deno test`,
`ci.yml:170-172`):

| # | Test |
|---|---|
| M1 | C3's migration adds `closed_at`, the check, the `before update of account_id` trigger and the revoke on its function |
| M2 | Exactly one `knowlu-consent-sweep` job, daily. Its command is exactly the delete above: it deletes from `consents` alone and reads only `accounts` besides. Its minute is shared with no other nightly job in the corpus (`cronJobs`, `:2230-2233`; the pattern at `:2262-2268`) |
| M3 | No migration carries `delete from public.consents` outside that job's command |
| M4 | Exactly one `knowlu-events-sweep` job, daily, deleting from `telemetry_events` and `corrections` only, on `received_at` with `interval '2 years'`, never on `ts`. Both indexes exist. Its minute is its own |
| M5 | The latest `delete_google_grant` deletes `judgments` with exactly `account_id = p_account and origin = 'gmail_api'`; the latest `delete_mail_address` reads the mailbox's `account_id` before any delete and deletes that account's `judgments` with `origin = 'forward'` after the six child deletes and before the mailbox row. Both keep `security definer`, their `search_path`, and re-issue their revoke and grant. **It replaces** "the last delete_google_grant keeps judgments (Q9 (a)(ii))" (`:1510-1515`), which is deleted, not inverted in place; the PR names the replacement and the ruling that supersedes it (amendment D6), and `contract-reviewer` reads it |
| M6 | The standing rules still hold: forward-only (`:1180-1187`) and no `create table` for a table C1 owns (`:1190-1210`) |
| M7 | None of B2's three migration files contains `\bmodels\b`, comments included (the `:3893-3898` pattern) |

**Existing pins T2 must move, each named in the PR** (all in `migrations_test.ts`, all red the moment a
new migration lands, for reasons unrelated to B2):
- **The six "stamped after every other file" pins.** Each lists, by suffix, every migration later than its
  anchor: `:983-987` (definer_trigger_execute), `:1017` (client_table_rights, which asserts it is the
  newest file with `files.at(-1)`), `:2424-2432` (mail_last_lapsed_at), `:3777-3792` (mail_follow_ups),
  `:3961-3967` (comp_guards) and `:4093-4099` (task_effort_anchors). Each gains B2's three suffixes;
  `:1017`'s `at(-1)` assertion becomes the same suffix-list form.
- **The function count**, "today's corpus should parse exactly 51 function creations" (`:347`), moves to
  54 (C3's trigger function and migration 3's two), with the comment above it extended to name them.
- **The two `delete_mail_address` pins that read it through `mailFunction`**, which asserts the mail
  migration's definition governs (`:2089-2097`): the step-order test (`:2107-2130`) and "Disconnect never
  touches the allowance" (`:2203-2204`). Both move to the latest definition, keep every step and its order,
  and the step list gains the account read and the judgments delete.
- **The definer-revoke scan** (`:776-782`) needs no edit; it now also reads migration 3's two definitions.

**In a new pgTAP file, `cloud/supabase/tests/10_retention_test.sql`** (the `cloud-rls` job,
`ci.yml:296-334`; not a required check yet, so the PR names its result):

| # | Case |
|---|---|
| P1 | The purge's update (`account_id = null, ip = null`) stamps `closed_at`, and keeps `subject_hash`, `kind`, `version`, `price_cents` and `accepted_at` |
| P2 | Deleting the `accounts` row stamps `closed_at` through the foreign key |
| P3 | The sweep's own command text, run on rows closed 3 years and a day ago and 3 years less a day ago, deletes the first and keeps the second. It keeps an attached row accepted ten years ago, and leaves `deleted_accounts` alone |
| P4 | A detached row without `closed_at`, or an attached row with one, is refused by the check |
| P5 | The events sweep's command deletes rows received 2 years and a day ago, keeps 2 years less a day, and deletes a row whose `ts` is in the future but whose `received_at` is old. `judgments` and `rules` are untouched |
| P6 | `delete_google_grant(A)` deletes A's `gmail_api` judgments and the `rule_evidence` rows that point at them; it keeps A's other origins, A's rules, the evidence of A's other judgments, and B's `gmail_api` rows |
| P7 | `delete_mail_address` on one of A's two mailboxes deletes every `forward` judgment of A (both mailboxes', D6's accepted cost), nulls the `judgment_id` of A's other mailbox's undelivered claims and keeps those claims, and keeps A's other origins and B's `forward` rows. On a mailbox id that does not exist it deletes no judgment |
| P8 | The failed-purge case: a row detached and stamped 3 years and a day ago, whose `subject_hash` is the hash of an existing account's address, is kept by the sweep's command; the same row with no such account is deleted |

**What must still pass:** the whole RLS suite, `01` to `09`. In particular F2 (`05_functions_test.sql:66-79`,
no client role may run the new trigger function), C9 (`01_coverage_test.sql:207-229`, with the new
`stamp_only` row) and C7's fixture control, so the new file rolls back what it writes.

## 6. Knowlu's own mail, and the console facts

### D15. The three mail sentences and security@

**The sentences.**
- `:110`: "Mail to those addresses passes through Cloudflare's email routing and is kept in a mailbox
  Google hosts."
- `:128`: Cloudflare, for "this website, the downloads, and passing on mail sent to our own
  addresses".
- `:134`: Google "hosts the mailbox our three addresses deliver to, so it holds any mail you send us".

**The order rule.** The page publishes with the tag first, and the addresses move after the deploy.
- A new mailbox host is "a new company on the list", which the page's rule calls a change that
  matters (`:235`). It is asked for in a bump.
- Moving the addresses before the page names the new host would make `:110` and `:134` false until the
  next bump.
- Throughout, [MAILBOX HOST] is a placeholder. C21 records which company it is (D16, item 6); this spec
  does not guess it.

**Wording, by outcome.**

| Outcome | `:110` | `:128` (Cloudflare) | `:134` (Google), and the list |
|---|---|---|---|
| **1. The move is planned for after v0.4.2's tag** (the order rule) | "Mail to those addresses passes through Cloudflare's email routing and is kept in a mailbox Google hosts, until we move it to a mailbox [MAILBOX HOST] hosts; this page will then name [MAILBOX HOST] alone." [NEW]; [TRUE NOW] and [CONDITIONAL] | "this website, the downloads and, until we move our mailbox, passing on mail sent to our own addresses" [NEW] | Google: "hosts the mailbox our three addresses deliver to until we move it, and the form you fill in if you apply to the pilot, so it holds any mail you sent us before the move and your pilot answers." [NEW]. A new item: "[MAILBOX HOST] — will host the mailbox our three addresses deliver to, once we move it, so it will hold any mail you send us." [NEW]; [CONDITIONAL] |
| **2. The move happened before the tag** (against the order rule) | "Mail to those addresses is kept in a mailbox [MAILBOX HOST] hosts." If Cloudflare still routes it: "passes through Cloudflare's email routing and is kept in a mailbox [MAILBOX HOST] hosts." [NEW] | "this website and the downloads", unless routing stays [NEW] | Google: "hosts the form you fill in if you apply to the pilot, so it holds your answers." A new item names [MAILBOX HOST]. [NEW] |
| **3. No move is planned before a later bump** | as published [REWRITE]; [TRUE NOW] | as published | as published |

In outcome 1, after the move a later tag drops the old host from these sentences. That names nothing
new, so it is a smaller change: a `Last changed` date and no re-ask.

**Google stays on the list in every outcome.** The pilot form lives in "Knowlu's Google account"
(`:110`).

**security@ (`:228`).** "security@knowlu.com reaches the person responsible for security at Knowlu
directly." It holds after the move. The incident plan (`docs/reference/incident-plan.md:95-101` on branch
`docs/v042-incident-plan`, PR #95) makes the three addresses aliases of one business mailbox, and says mail
to security@ "reaches the person responsible for security directly, as the page promises, and does not
wait on whoever reads support@ and hello@". It names nobody in the file by design: who that person is goes
in a private record (`:112-113`). The sentence claims delivery to that person, not that nobody else can
read it, so a second reader of the mailbox does not make it false. **Decision:** `:228` stays as it is.

**The pilot deadline.** The roadmap and the incident plan want the business mailbox before the first pilot
student (roadmap `:1125`; incident plan `:99-101`), and the incident plan holds the move until a release
names the new host (`:97-99`). The next planned bump after B2 is B3, at v0.4.10 (roadmap `:685`). So
outcome 3 forces an unplanned privacy bump, with its own Contract PR and re-ask, if the first pilot
student comes before v0.4.10 ships.

**Recommendation.**
- Outcome 1 if Quinn can name the mail host before T3 starts. Otherwise outcome 3, with the move riding B3
  at v0.4.10, and the first pilot student waiting for it, as the incident plan already says.
- Whether these sentences ride B2 or a later bump is question 7.

### D16. C21: the console facts the page states

**Decision.** Before the PR leaves draft, each fact below is read where it lives and written into a new
file, `docs/reference/console-facts.md`: the fact, the date it was read, and who read it. The main
session reads what it can reach. Quinn reads the dashboards only Quinn can open. `docs-keeper` writes the
file.
- A sentence publishes only if its fact is recorded and matches (the rewrite's D13,
  `2026-11-17-legal-pages-rewrite.md:303-308`: console-fact sentences publish only after C21 records the
  fact).
- A mismatch changes the sentence, never the record. This is this spec's rule, not the rewrite's: the
  record is what the console showed on the day, and the page is fitted to it.
- No value is written here in advance. Records name kinds of things, never a personal address, an
  account, a key or a secret.

| # | Fact the page states | Page | Where it is read |
|---|---|---|---|
| 1 | Backups of the database roll off "within 30 days" (published under Q-P9 with no C21 record) | `:61, :196` | Supabase, production project: the backup and point-in-time settings, and the plan's stated retention |
| 2 | The sign-in security log: its fields (time, IP address, app or browser) and "at most 30 days" | `:76, :205` | Supabase, production: the Auth log's retention on the plan, and the fields of one row (looked at, not copied) |
| 3 | Forwarded mail expires from storage after one day | `:132, :167, :172, :199` | AWS (us-east-2): the production receiving bucket's lifecycle rule, its days and prefix; the code side is `mail-process/sweep.ts:5` |
| 4 | Amazon's notice carries the headers, never the text | `:167, :173` | AWS: the production receipt rule's actions, and whether its notification carries content |
| 5 | Mail to support@, security@ and hello@ passes through Cloudflare's routing | `:110, :128` | Cloudflare: the domain's email routing rules, recorded as the kind of destination, never an address |
| 6 | Which company hosts the mailbox those addresses deliver to | `:110, :134` (D15) | The routing destination and the mailbox's own console |
| 7 | The pilot form and its answers are in Knowlu's Google account | `:110` | Google Forms: the form's owner is the company's account (recorded as such, no address) |
| 8 | The Google connection's state: testing or production, the user cap, the seven-day expiry, and the scopes listed; and what sign-in asks Google for | `:153, :164`; D6, D8 | Google Cloud, the OAuth consent screen's audience page; the scopes compared with `google_scopes.ts:5-6`, so the Calendar permission live on the day is recorded (D6). Production Supabase Auth's Google provider settings, for the scopes sign-in asks for, compared with the consent screen's list (D8; the app's URL carries none, `account.rs:288-293`). The submission changes this state, so `:164` is reworded to the state on the day of the tag. If the switch to production happens at the submission, `:164` states that the app is unverified and capped at 100 users, in words checked against the console that day |
| 9 | OpenRouter sends every request under zero data retention and trains on nothing | `:129, :136, :158` | **unverified** code side. Check: the request flags in the judgment path's OpenRouter call under `cloud/supabase/functions/_shared/`. Console side: the OpenRouter account's privacy settings |
| 10 | CoreWeave and DeepInfra answer on zero-retention endpoints that train on nothing | `:130-131, :136` | The provider listing for each pinned model on OpenRouter, as shown on the day read |
| 11 | Every administrative account uses two-step sign-in (C34) | `:142` | Each console's security page: Supabase, AWS, Cloudflare, Stripe, Google Cloud, OpenRouter, Resend, GitHub, the mailbox host, the registrar and DNS, and any tool connected to the production database. Recorded as yes or no per console |
| 12 | The database is encrypted at rest | `:52, :80, :227` | Supabase's own documentation for the plan, with the date read |
| 13 | No cookies are dropped by anyone else | `:232` | A live request to knowlu.com's pages (the response's `Set-Cookie` lines) and the Cloudflare features that set cookies |
| 14 | The retention jobs exist on production after B2's push, and migration 3's two functions are the live definitions | `:154, :198-204` | Read-only on production: job names and schedules from `cron.job`, and whether each function's live body names `judgments`, nothing else |
| 15 | Link is the seller of record (Managed Payments on) | `:78, :127` | v0.4.1's record of its S1 check, cited, not read again |

Each processor's region and data processing agreement are recorded too, as the rewrite's C21 asks
(`2026-11-17-legal-pages-rewrite.md:851`). The page gains no region sentence (D13 there).

## 7. The panel, the pins, publication and the live proof

### D17. One key, the panel's lines, and the pins (C18)

**One key.**
- `PRIVACY_CHANGES` holds exactly one key, [B2 DATE]. The 2026-11-21 key and its nine lines are
  deleted, not kept beside it (`app/tests/ui_account_privacy.rs:227-234, 278-290`).
- Line 1 stays built from the reply's `current` (`reconsent.js:58-61`).
- The panel keeps Accept, Settings and the policy link, and no way to dismiss it
  (`ui_account_privacy.rs:174-189`).

**The lines.** All are [NEW] except the last two, which are [REWRITE] (`reconsent.js:31-32`). The
existing pins hold every line to no four-digit run and no "AI" (`ui_account_privacy.rs:259-276`).

1. "Assignment titles from homework sites are sent to the model with each judgment, as every task's
   title is; the last version said they were not, and that was wrong."
2. "Disconnecting Gmail, or a mailbox you forward to Knowlu through Amazon Web Services, now deletes the
   records of what Knowlu decided about that mail, as the last version said; until now they were kept."
   It names Gmail and Amazon, so the rewrite's C18 row stands (`2026-11-17-legal-pages-rewrite.md:781,
   848`). If Quinn declines migration 3 (D7), it becomes instead: "The records of what Knowlu decided
   about your email, received through Gmail or through Amazon Web Services, stay until you delete your
   account; the last version said disconnecting deleted them, and that was wrong."
3. "The policy now says how Knowlu reads Google Calendar and Gmail, what it keeps from each, and who
   else sees them."
4. "The record of a subscription agreement is described as what it holds: that you agreed to a
   renewing subscription, the price, the terms version, the moment and the IP address."
5. "Homework sites, and the places Knowlu keeps things on your computer, are described by kind, so
   adding a homework site needs no new policy."
6. "A later version will tell Knowlu, with none of your content, when one of your sources could not be
   read; the policy says what that report holds."
7. "Consent records are deleted 3 years after an account is, and events and corrections after 2 years,
   by jobs that run every day."
8. With D11 item 2: "A later version will bring in older mail from a school Microsoft 365 mailbox at
   setup; the policy says how."
9. With D15 outcome 1: "Our support mailbox is moving to another company; the policy names it."
10. "Until you accept, Knowlu keeps today's page and your calendar up to date, but does not sync, import
    or read anything else new."
11. "To leave instead, use Settings → Delete my data."

**The pins** (`test-writer`, written first, red against today's page).

| File | Change |
|---|---|
| `engine/tests/site.rs` | **Moved, each named in the PR:** `:225` (the computer's name, D4), `:386` (the credential store, D4) and `:549` `TAIL` (the replies from homework sites, D3). **Unchanged, because D7 keeps their sentences:** `:458-472` (the Gmail disconnect), `:612-650` (the mailbox's decision records) and `CLAUSE` at `:715-719`. They move only if Quinn declines migration 3 |
| `engine/tests/site.rs` | **New:** D3's `:118` sentence present and the two C15 sentences absent; D4's sentences present, and "These things live on your PC", "the name Windows gives the computer" and "your Windows build" absent; D5's six sentences present and "Knowlu signs in to zyBooks and VHL" absent; D6's heading and sentences, and the Limited Use sentence with its link held verbatim (no pin holds it today); D9's sentence present and "the renewal terms you were shown" absent; D10's entry, its `:60` qualifier and the `pilot-privacy.html:72` qualifier; D11 item 2's sentence after the pinned `:309` text; in `pilot-privacy.html`'s `<main>`, D3's `:52` sentence present and "zyBooks" absent |
| `engine/tests/site.rs`, terms | **New:** "about 3 days" twice and "at least 3 days" nowhere; "start with Windows" absent; no "zyBooks", "VHL" or "Blackboard" in the terms' `<main>`; D12's password clause present |
| `app/tests/ui_account_privacy.rs` | **Unchanged:** `:236-244` ("Gmail" and "Amazon", C18), which line 2 keeps true. **Retargeted:** `:249-256` from the 2026-11-21 words to B2's: "Google Calendar", "homework sites", "titles", "decided about that mail", "3 years", "2 years" and "could not be read" |
| `app/tests/ui_wizard.rs` | **New:** `wizard.js`'s Google line equals D8's sentence, and names the same three things as `privacy.html:153` |
| unchanged tests whose values move | `bundle_config.rs:142-162` (`PRIVACY_VERSION` and the page), `ui_wizard.rs:307-316` (`TOS_VERSION` and the terms), `price_catalog_test.ts:377-385` (`TERMS_VERSION` and `TOS_VERSION`), `site.rs:344-356` (`Last changed` on or after the version) |

### D18. Publication, and who is re-asked

**Decision.**
- **The tag publishes it.** B2 publishes only through v0.4.2's tag: `release.yml` deploys `site/`
  (`:294-298`), and `site.yml` refuses while `site/privacy.html` differs from the latest Release's
  (`site.yml:111-116`). One consequence: from B2's merge to the tag, no site change can publish. So:
  - the `site` environment's first run, owed in v0.4.2 (`HANDOFF.md:96-114`), happens before B2
    merges. That lane already decides it: no v0.4.2 change to `site/`, B2 named, merges before its first
    run (`docs/specs/2026-12-01-site-environment-design.md`, worktree `v042-site-env`, D7 step 2). §8's
    Order holds the merge on it;
  - B2 is the last site-touching PR before the tag.
- **When B2 merges depends on whether C1 rides the same tag** (question 10).
  - **C1 in v0.4.2's tag.** B2 merges first; C1 branches from it and is built, reviewed and proved
    (c1 D9); the terms email goes at least 14 days before the tag (c1 D6). So [B2 DATE], both pages'
    `Effective` date, precedes go-live by at least the notice period, and by C1's build time as well
    where the email follows C1's merge (c1 §3's Order). This is accepted: `site.yml` refuses every publish
    from the merge to the tag (above), so neither page can be read before go-live and the old pages stay
    up until then; checkout records [B2 DATE] only after the page is up (D12); and the migrations behind
    the [TRUE WITH B2] sentences reach production after the merge (§8 step 9). The cost: on go-live day
    both pages show an `Effective` date some weeks back.
  - **C1 not in the tag** (c1 D9, "C1 slips"). B2 merges the same UTC day as the tag where possible, so
    that its `Effective` date is the day the page goes live. The terms email still goes 14 days ahead,
    before the merge, once T3's terms text is final (§8's Order, under step 5). It names the change and
    the release that brings it ("v0.4.2"), never a version date, so a merge that slips cannot make it
    name a version that never ships.
  - **Recommended:** C1 in the tag.
- **The version** is the merge date, [B2 DATE] (D12).
- **The restamp rule.** [B2 DATE] is written into the PR before the reviews and the staging proof, but
  it must equal the merge date. If the merge slips past that day, `contract-engineer` restamps every
  occurrence in one commit: `app/src/account.rs:24-25`, `site/privacy.html:48-49`, `site/terms.html:48`
  and `:139`, `price_catalog.ts:94` and the `PRIVACY_CHANGES` key. The version ties catch any one it
  misses (D17's last row). A date-only restamp needs no new proof and no new review round; it is named in
  the PR. The terms email names no version date (§8's Order, under step 5), so a restamp never makes it
  wrong and it is not sent again.
- **The cloud goes first.** The three migrations reach production before the tag's site deploy. All
  three are safe to run early: C3 and C4 delete nothing for years, and migration 3 only makes a
  disconnect delete what the published page already says it deletes. So the sentences they make true are
  true when the page goes live.
  - The route is `supabase db push` against each project (`cloud/supabase/README.md:13-14, 137`):
    staging first, then production on Quinn's word.
- **The billing functions follow the page** (D12).
- **Who is re-asked:** every account whose recorded privacy version is earlier than [B2 DATE]. The
  gate is `privacy_gate` (`app/src/account.rs:1488-1494`).
  - On production that is Quinn's two accounts (ruling 48; roadmap `:704-706`). Each is asked once,
    in v0.4.2, and continues after Accept.
  - Their recorded privacy version is **unverified** (`HANDOFF.md:94-96` records only the terms).
    Either way it is earlier than [B2 DATE]. Count (a) reads it (D12).
  - **The 2026-11-21 lines.** The one-key rule deletes the 2026-11-21 key and its lines
    (`reconsent.js:23-33`), so an account recorded below 2026-11-21 would never see those changes listed:
    KNOWLU LLC, Link, Resend, the legal-demand exception, the pilot form, and the rest. If count (a) or
    (b) finds such an account and it is Quinn's, Quinn accepts the 2026-11-21 changes in writing before
    the tag, the way the terms of 2026-11-21 were accepted (`HANDOFF.md:94-96`). If it is not Quinn's
    (count (a)'s premise is that one can exist, D12), it holds the tag and Quinn decides: either that
    account is emailed the 2026-11-21 changes, or B2's key carries a line naming them. The terms gate
    covers only the terms (question 12).
- **The email the page promises for a material change** (`:235`) goes by hand, because C2 is not
  built. On production that is to Quinn.
- **Google's submission** follows the deploy. The main session first confirms that the live page
  carries D6's sentences; then Quinn submits (ruling 39).

### D19. The live proof

The main session runs it against staging, with a scratch profile on a scratch vault, driven through
the DOM. No subagent holds a session.
1. **Deploy to staging.** The three migrations, then the three billing functions, from the PR head. From
   here, a migration is never edited (the rule under *Rules for all three migrations*).
   - **Any lane that deploys `billing-checkout`, `stripe-webhook` or `billing-jobs` to staging.** If it
     has merged, the PR head is rebased onto a `main` that contains it before this deploy, so staging keeps
     that lane's change. This step never runs during that lane's staging proof, whose functions it would
     overwrite: it waits until that proof has finished. Today that is the guard (D12; guard §8) and the
     billing-log lane, whose branch edits `billing-checkout` and `billing-jobs`. The billing-log lane
     (PR #97) and the auth fix (PR #96) have merged to `main` since this note's code reads (`main` at
     `d550ea45`, before both; reported 2026-12-01, not read in this worktree), so the PR head is rebased
     onto a `main` that contains them before this step.
2. **The re-ask.** Make a scratch account with the PR build. Then, in staging's SQL editor, set that one
   account's `privacy_version` back to 2026-11-21 with one statement guarded on its id, and read it back:
   `privacy_status` reports the account row's value (`functions/account/handler.ts:321, 341`). Start the
   PR build again.
   - The panel appears once. Line 1 names [B2 DATE] and the lines are D17's.
   - Settings opens with the panel up.
   - Accept reads back [B2 DATE] from `privacy_status`. The next slot syncs and imports.
   - A relaunch shows no panel.
3. **The wizard and the terms half.** On a fresh scratch profile, sign up with the PR build.
   - The wizard's Google line reads D8's sentence.
   - The wizard's terms link opens the B2 terms (version [B2 DATE]).
   - A read-only check on staging finds the new account's `tos_version` and `privacy_version` at
     [B2 DATE], and one `tos` and one `privacy` consent row at [B2 DATE].
4. **The terms.** `GET /billing-checkout` offers terms version [B2 DATE]. An offer from before the
   change is refused with the 409 (`docs/reference/price-change.md:111-112`).
5. **Deletion.** Delete the scratch account in the app. A read-only check on staging finds its consent
   rows with no account id, no IP and a `closed_at`, none deleted, and its tombstone present.
6. **The disconnects (D7).** A scratch account that is a Gmail test user connects and then disconnects.
   Its `gmail_api` judgments are gone, and its other judgments remain. A scratch account with a forwarded
   scratch mailbox that has had mail judged disconnects it: its `forward` judgments are gone, and its
   other judgments remain. Counts only. If no Gmail test user or scratch mailbox can be used, P6 or P7
   stands in and the PR says so.
7. **The pages.** Read `privacy.html`, `terms.html` and `pilot-privacy.html` from the PR head. Each D
   decision's sentences are where this spec puts them.
8. **Clean up.** Remove the scratch profile, vault and credentials.

After the tag, read-only on production:
- the four sweep jobs by name, and migration 3's two functions as the live definitions (D16, item 14);
- Quinn's two accounts at privacy [B2 DATE] after their Accept, and at terms [B2 DATE] once Quinn
  records the terms rows (D12). If C1 rides the same tag and Quinn takes C1's question 2, Quinn accepts
  in the app, the hand-recording falls away, and this terms read is C1's (c1 D8), not B2's.

The PR says what was run and what was seen.

## 8. What must not break, and the tasks

### What must not break

- **VISION and the two overriding rules.**
  - "Fetch on device, think in the cloud": D5 says it more plainly and changes no code.
  - B2's code collects nothing new. C3, C4 and migration 3 only delete, and the calibration clause only
    narrows a read. The failed-route entry is conditional.
  - Nothing in B2 names a person's vault, machine, account or credential. Quinn's two accounts are
    handled by procedure, not code, and the C21 records name kinds, never addresses.
  - No engine file changes, so no frozen reference is touched.
- **The panel.** One `PRIVACY_CHANGES` key, equal to `PRIVACY_VERSION`. No way to dismiss the panel.
  Line 1 built from `current`. No four-digit run and no "AI" in the lines.
- **The version ties.** `PRIVACY_VERSION` equals the page's `Effective` and its "This page is version",
  and `Last changed` is on or after it. `TOS_VERSION` equals the terms' version and `TERMS_VERSION`.
- **The one-line promise** (`privacy.html:52`) is unchanged and still equals `wizard.js:117`'s
  `PRIVACY` (`ui_wizard.rs:267-278`).
- **The consent log.** It survives deletion, stripped, never deleted by the purge
  (`account/handler_test.ts:807-822`). The sweep never deletes a row of an existing account, attached or
  matched by address hash. The tombstone sweep stays at 90 days.
- **Rule promotion's 60-day reads, and the rules themselves.** Migration 3 deletes judgments and their
  evidence rows, never a rule.
- **The training export's three exclusions** (`migrations_test.ts:1395`) and the calibration query's
  pinned clauses (`calibration_cli_test.ts:152-165`), now five: the four pinned today (`:156-160`) and
  B2's.
- **The RLS suite,** F2, C7 and C9 included.
- **`privacy-guard.ps1`** passes.
- **Publication.** The page publishes only with the tag. The billing functions deploy after the page.
- **The legal pages' standing pins.** The pilot statement carries no platform words
  (`site.rs:772-787`). No "AI" appears on the legal pages (`site.rs:793-803`). The pages keep their
  stylesheets and carry no script (`site.rs:735-753`).
- **A pin moves only where B2 changes its sentence**, and the PR names each one.

### The tasks

Files are disjoint across T2, T3 and T4, which run in parallel after T1.

| Task | Agent (model, effort) | Files | Why this agent |
|---|---|---|---|
| T1 | `test-writer` (Opus 5.5, high) | `engine/tests/site.rs`, `app/tests/ui_account_privacy.rs`, `app/tests/ui_wizard.rs` | The pins first, red against today's page (D17) |
| T2 | `cloud-engineer` (Opus 5.5, high) | the C3, C4 and migration-3 files under `cloud/supabase/migrations/`; `migrations_test.ts` (M1-M7, the retired `:1510-1515`, and the existing pins listed under D14's tests); `cloud/supabase/tests/_setup.psql` (the `stamp_only` row); `cloud/supabase/tests/10_retention_test.sql` (P1-P8); `cloud/supabase/functions/_shared/price_catalog.ts:94`; `cloud/eval/calibration_query.sql` and `cloud/eval/calibration_cli_test.ts` (D6); `cloud/supabase/README.md`, in its Google connection and Forwarded mail sections only: `:40-44` (the Gmail disconnect now deletes the `gmail_api` judgments, amendment D6), `:104-105` (`delete_mail_address` now also deletes the account's `forward` judgments) and a cron line for `knowlu-consent-sweep` and `knowlu-events-sweep` beside the only cron list (`:116-118`). The guard's T4 edits the same file's Billing section, `:149-207` (guard §7); no other v0.4.2 lane edits the file. Whichever PR merges second rebases on the first and finds its lines by heading | `cloud/` is its area. Its tests come first, inside the task. **The account function is not edited** (D13). If Quinn declines the trigger, the purge PATCH gains `closed_at` and its pin at `handler_test.ts:807-822` moves in this task |
| T3 | `console-ui` (Opus 5.5, high) | `site/privacy.html`, `site/terms.html`, `site/pilot-privacy.html`, `app/static/js/carried/reconsent.js` (the lines only), `app/static/js/wizard.js:27` | `site/` and the panel are its area. It starts after questions 1, 6 and 7 are answered, because they choose sentences |
| T4 | `contract-engineer` (Opus 5.5, xhigh) | `app/src/account.rs:24-25` only; later, any restamp (D18) | It is on the contract list |
| T5 | main session (Quinn for the consoles only Quinn can open, and the SQL editor) | none in the repository | The C21 reading (D16), production counts (a) and (b) (D12), the staging deploys, the live proof (D19), the production reads after the tag, and the hand-recorded terms rows (none if C1 rides the same tag and Quinn takes C1's question 2: Quinn accepts in the app, and count (b) becomes c1 D6's notice count, D12) |
| T6 | `docs-keeper` (Sonnet 5.5, high) | `docs/reference/console-facts.md` (new, from T5's notes), `HANDOFF.md`'s privacy lines, `docs/reference/app.md:232-234` (the privacy version, stated as a literal and already stale) | Documents only |
| T7, contingency | `contract-engineer` (Opus 5.5, xhigh), then `contract-reviewer` (Opus 5.5, xhigh) | the terms revert: `site/terms.html`, `app/src/account.rs:24`, `price_catalog.ts:94`, the terms pins in `engine/tests/site.rs` | Only if count (b) finds an account that is not Quinn's and C1 is not in the tag (D12). It touches the contract list and a version tie |
| Review | `contract-reviewer` (Opus 5.5, xhigh) | the `account.rs` diff, the three migrations, and the retired Q9 pin with its replacement M5 | Contract-list and migration diffs, and a pin that records a Quinn ruling |
| Review | `reviewer` (Opus 5.5, high) | everything T1, T3 and T6 changed | Pre-push review. Reports land in `docs/reports/` |
| Merge | `integrator` (Opus 5.5, high) | the one squash merge, last among v0.4.2's site-touching PRs (D18) | The merge train |

**Order.**
1. Quinn answers the questions in §9.
2. T1.
3. T2, T3 and T4, in parallel. `cloud-engineer`'s Calendar-permission check (roadmap `:1111`) runs here
   too, so D16 item 8 records the result before the merge.
4. T5's C21 reading and T6.
5. The reviews.
   - **The terms notice** (c1 D6; D12). Once T3's terms text is final, and at least 14 days before step
     11, the main session sends the hand email to every account whose terms version is below [B2 DATE]:
     on production today, that is Quinn (ruling 48). The email names the change and the release that
     brings it ("v0.4.2"), never a version date, so a restamp (D18) cannot make it wrong. There is one
     email: whichever comes first, this step or the email in c1 §3's Order, sends it, once only, and the
     other does not send it again. Step 11 waits until the 14 days have passed. If count (a) or (b) later
     takes the terms half out, the same route says the change is withdrawn.
6. The staging live proof.
7. **Count (a)** on production, read-only: accounts that are not Quinn's, and each account's
   `privacy_version` (D12, D18). A bad result takes the terms half out of the PR before step 8. An
   account that is not Quinn's and is recorded below 2026-11-21 also holds the tag until Quinn decides
   (D18).
8. The merge, only once the `site` environment's first run is done (site-env D7; D18). If it falls on a
   later day than [B2 DATE], the restamp commit first (D18).
9. Production migrations.
10. **Count (b)**, immediately before the tag. A bad result holds the tag until C1 or T7 merges. Under
    C1's question 2, c1 D6's notice count runs here instead (D12). Either way the read includes each
    account's `privacy_version`, and an account that is not Quinn's and is recorded below 2026-11-21 holds
    the tag until Quinn decides (D18).
11. The tag.
12. The billing functions (with the guard, if it merged and has not gone to production; D12).
13. The production reads.
14. Quinn submits to Google.

C1's PR branches after step 8.

## Review r1: what was done

Sources: the reviewer's report (`docs/reports/2026-12-01-b2-review.md`, findings I1-I3, M1-M12) and the
code fact-check (six "wrong" items, W1-W6, and ten "missing" items, X1-X10, numbered in the order the
fact-check gave them). Every item was re-read in the code before it was applied.

**The reviewer's findings.**
- **I1** applied. D12 runs count (a) before the merge and count (b) immediately before the tag; both are
  in the Order list (steps 7 and 10). T7, the named terms revert, is a contingency task.
- **I2** applied. Migration 3 also redefines `delete_mail_address` to delete the account's `forward`
  judgments (amendment D6's rule for rows with no mailbox). The published sentences stay, [TRUE WITH B2].
  D17 line 2 is rewritten, M5 and P7 cover two mailboxes on one account, and question 3 is reduced to
  C33's `address_id`.
- **I3** applied. D7 states that amendment D6 supersedes Q9 (a)(ii). M5 replaces
  `migrations_test.ts:1510-1515`, which the PR names and `contract-reviewer` reads. In D17's pins table,
  `site.rs:458-472`, `:612-650` and `:715-719` move only if migration 3 is declined.
- **M1** applied. D8's check is now production Supabase Auth's Google provider scopes against the consent
  screen, folded into D16 item 8.
- **M2** applied. D9 closes the item with `accounts.sql:27` and the webhook's write.
- **M3** applied. D15 cites the incident plan, drops the "unverified" and keeps `:228`. Question 7 now
  weighs the pilot deadline and B3 at v0.4.10.
- **M4** applied. D17 line 2 names Amazon, so the C18 pin (`ui_account_privacy.rs:236-244`) stays and
  there is no departure from the rewrite.
- **M5** applied. "a class" is in D10's never-sent list.
- **M6** applied. The permission sentence holds under either Calendar permission. The access sentence
  states what the function reads today. The permission check is scheduled before the merge, and D16
  item 8 records it.
- **M7** applied. D19 step 2 states how a below-version account is made on staging. Step 3 covers the
  terms half: sign-up, the version read-back and the terms link.
- **M8** applied. D18 has the restamp rule, and *Rules for all three migrations* has the rule that a
  migration is never edited once it is on staging.
- **M9** applied. D11 item 2's sentence covers missed mail too; v0.4.21 states the look-back.
- **M10** applied. Count (a) reads `privacy_version`, and question 12 covers the case.
- **M11** applied. `pilot-privacy.html:52` is reworded by kind (D3), with a new pin.
- **M12** applied, using the second of the reviewer's fixes. The sweep skips rows whose `subject_hash`
  matches an existing account's address hash, P8 proves it, and its cost is in question 11. The first
  fix (only naming a known limit) was not used, because the brief's rule is that a live account's
  consent rows are never deleted.

**The fact-check's "wrong" items.**
- **W1** (Calendar pooling) applied. D6's unverified item is replaced by the facts: the export has
  excluded `events` since the provider swap, and promotion is per account. The one pooling read is the
  calibration query, and D6 now adds a clause to it (question 5).
- **W2** (D9's sentence order) applied: the last (sixth) sentence, and "which plan you are on" in the
  fifth.
- **W3** (F7's list) applied: `:178` and `:197` added.
- **W4** (D13's precedent and F2 cite) applied: `client_table_rights.sql:19-20`,
  `05_functions_test.sql:66-79`.
- **W5** (D16's cite) applied. The claim sits in D16's rules, not in row 3. The rewrite is now cited
  only for D13, and "a mismatch changes the sentence" is marked as this spec's own rule.
- **W6** (D5 sentence b) applied. It now says knowlu.com lists the sites and marks the ones still to
  come. The roadmap's "the app and" is dropped.

**The fact-check's "missing" items.**
- **X1** (the six "stamped after" pins) applied: they are listed under D14's tests and in T2.
- **X2** (the Q9 pin) applied, as I3.
- **X3** (`cloud/supabase/README.md:40-44`) applied: it is in D2's documents and T2.
- **X4** (C9 and the stamp-only allowlist) applied: D13 step 2, and `_setup.psql` added to T2.
- **X5** (the cascades) applied: D7 names `rule_evidence` and the two `set null` links, and P6 and P7
  assert them.
- **X6** (D6's no-column delete) applied, as I2.
- **X7** (Amazon) applied, as M4.
- **X8** (`pilot-privacy.html:52`) applied, as M11.
- **X9** (`docs/reference/app.md:232-234`) applied: it is in D2's documents and T6.
- **X10** (the word "models") applied: *Rules for all three migrations* and test M7.

**Found during this revision, in neither report.** Migration 3 turns three more existing pins red, and
T2 now lists them: the function count, "exactly 51 function creations" (`migrations_test.ts:347`), and
the two `delete_mail_address` pins that require the mail migration's definition to govern
(`:2089-2097`, used at `:2107-2130` and `:2203-2204`).

### Cross-document read

A read across v0.4.2's sibling drafts (the guard, C1, the site environment and the rejoin lane, each in its
own worktree) found six items where this note had to change.
- **Deploy order with the guard** applied. D12 now says the guard deploys the same three functions, which
  import `price_catalog.ts`. None of the three goes to production from `main` between B2's merge and the
  tag's site deploy. A guard that has merged but not gone to production goes with the tag's step 2, and its
  production proof follows. D19 step 1 deploys from a head that contains a merged guard, and never during
  the guard's staging proof. Order step 12 points to D12.
- **The merge day with C1** applied. D18 now splits on whether C1 rides the tag. If it does, [B2 DATE]
  precedes go-live by the notice period and C1's build, which is accepted because `site.yml` refuses every
  publish in between. If C1 slips (c1 D9), B2 merges on the tag's day. Question 10 asks Quinn to choose,
  and recommends C1 in the tag.
- **The 14-day terms notice** applied. Order step 5 carries the hand email (c1 D6), and D12's notice
  bullet points to it.
- **Quinn's acceptance under C1's question 2** applied in D12, T5 and D19's after-tag read, with one line
  in Order step 10 so that the count it runs agrees with D12.
- **The `site` environment's first run** applied. The question that was the first half of question 10 is
  gone, D18 cites site-env D7 step 2, and Order step 8 waits on it.
- **Shared documents** applied for this note's part: T2 names the guard's Billing section of
  `cloud/supabase/README.md` and says the PR that merges second rebases. The `app.md` items are for the site
  environment, C1 and the rejoin lane.

## Re-review: what was applied

Source: `docs/reports/2026-12-01-b2-rereview.md` (PASS; six Minor findings, N1-N6, and two new questions).
Each was applied as the re-review words its fix, and nothing else in the note changed.
- **N1** applied. The terms email names the change and "v0.4.2", never a version date. Whichever of §8's
  Order step 5 or the email in c1 §3's Order comes first sends it, once only. This is in Order step 5,
  D18's "C1 not in the tag" branch and the restamp rule. Question 14 asks it.
- **N2** applied. D19 step 1's rule covers any lane that deploys `billing-checkout`, `stripe-webhook` or
  `billing-jobs`: the PR head is rebased onto it if it has merged, and the step never runs during its
  staging proof. It records that the billing-log lane (PR #97) and the auth fix (PR #96) have since merged.
- **N3** applied. Question 10 names the weeks-long billing-deploy freeze and its way out: a billing deploy in
  that window goes from the last `main` commit before B2's merge, with the fix cherry-picked, on Quinn's word.
- **N4** applied. T2's README edit, and D2's list of documents, gain `:104-105` and a cron line for the two
  sweeps beside `:116-118`. T2 names the two README sections B2 edits. The guard's Billing section is the
  only other v0.4.2 edit to that file.
- **N5** applied. *What must not break* reads "now five" (`calibration_cli_test.ts:156-160` pins four today).
- **N6** applied. In D18, an account that is not Quinn's and is recorded below 2026-11-21 holds the tag at
  count (a) or (b), and Quinn chooses between an email and a line in B2's key. Order steps 7 and 10 carry
  this, and question 12 asks it.
- **Roles.** The agents paragraph and the tasks table now match the 2026-12-01 map: `implementer` is Opus 5.5
  `medium` and `docs-keeper` Sonnet 5.5 `high`. Every other agent keeps the model and effort it had.
- **Questions.** They are now the last section, each with one recommendation and one reason. Questions 1-12
  keep their numbers, because this note's sections cite them (no sibling note cites them by number). The
  re-review's two new questions are 13 and 14.

## 9. Questions that are Quinn's

The full list of what you must decide. Each has one recommendation and one reason.

1. **The truth rule (D1).** B2 keeps your Q-P9 stance for features not built yet (F7-F10). It corrects now
   every sentence that says less is sent or kept, or more is deleted, than the code does, and every
   Google-data sentence. *Recommendation:* yes. *Reason:* Google reviews the live page at v0.4.2's tag, and
   F1-F4 are wrong about data today.
2. **Releases for C30 and C31 (D1).** *This computer only* (C30) and the Recommended kept sign-ins (C31) have
   no release in the roadmap. *Recommendation:* give each a release before v0.5.0's tag. *Reason:* otherwise
   their sentences must come off the page in the bump before v0.5.0.
3. **A release for C33's mailbox id (D7).** B2 builds amendment D6's deletes. What still has no release is
   C33's `address_id`, which lets a disconnect delete only that mailbox's records. *Recommendation:* give C33
   a release before the first pilot student. *Reason:* without it, a student who disconnects one of two
   forwarded mailboxes loses both mailboxes' decision records.
4. **The relay wording (D5).** *Recommendation:* take the six logins sentences, and let B3 be the short
   change D5 lists. *Reason:* "may be sent" would cover today and the relay alike, but it says less than a
   policy should.
5. **The calibration clause (D6).** As written, the calibration query in `cloud/eval/`, which is run by hand,
   would pool Calendar, Gmail and forwarded-mail judgments across accounts, which the published page says
   never happens. *Recommendation:* take B2's one clause, which leaves those three origins out as the training
   export already does, so calibration across accounts covers task judgments only. *Reason:* it costs
   nothing today, because nobody runs the tool, and the alternative holds back the Calendar sentence and
   Google's submission.
6. **Syllabi (D11, item 1).** *Recommendation:* B2 adds no syllabus text, and the syllabus release brings
   its own bump or rides B4 (this reverses the roadmap at `:694-697`). *Reason:* the page's own rule makes
   reading syllabi a change that must be asked for, so text carried early saves nothing.
7. **Knowlu's own mail (D15).** If you cannot name the host in time, B2 leaves the three sentences alone
   (outcome 3) and the move rides B3 at v0.4.10. If the mail has already moved, B2 carries outcome 2. Either
   way C21 records the host, and security@'s sentence stays. *Recommendation:* name the mail host before T3
   starts, so B2 carries outcome 1 and the addresses move after the tag's deploy. *Reason:* outcome 3 forces
   an unplanned privacy bump if the first pilot student arrives before v0.4.10 ships.
8. **The terms half rides B2, gated by counts (a) and (b) (D12).** If count (a), before the merge, finds an
   account that is not yours, the terms half comes out of the PR. If count (b), just before the tag, finds
   one, the tag waits until C1 or the terms revert (T7) merges. *Recommendation:* yes. *Reason:* the two
   counts close the window in which an account that is not yours could get new terms without being asked,
   and T7 is the named way back.
9. **The footer "A desktop app for Windows and Mac"** (`privacy.html:244`, `terms.html:148`), while draft A
   is unsigned. *Recommendation:* leave it. *Reason:* it is your site-wide line about the product's plan, not
   a term, and B2's body text claims no Mac.
10. **Does C1 ride v0.4.2's tag (D18)?**
    - If it does, B2 merges first. [B2 DATE], both pages' `Effective` date, then comes at least 14 days
      before they go live, and longer where the email follows C1's merge. Nobody can read either page in
      between, because `site.yml` refuses every publish from the merge to the tag.
    - It also freezes billing deploys. From B2's merge to the tag's site deploy, no billing function goes
      to production from `main` (D12), and under this choice that window is weeks long, not hours. A billing
      fix needed in it waits for the tag: the guard if it missed its pre-merge deploy, the billing-log lane's
      functions if they are not yet in production, or a hotfix. The way out: the fix is cherry-picked onto
      the last `main` commit before B2's merge, and deployed from there, on your word.
    - If C1 slips to the next number (c1 D9), B2 merges on the tag's UTC day where possible.

    *Recommendation:* C1 rides the tag, and you accept the earlier `Effective` date and the billing-deploy
    freeze, with the cherry-pick as its way out. *Reason:* B2's terms then reach every account together with
    their ask in one release, and an account that is not yours no longer forces the terms revert (T7).
11. **Where the consent sweep keeps rows longer (D13).** There are two cases. A detached row with no tombstone
    is dated from the migration. And the sweep skips any row whose address matches an existing account: that
    protects an account whose deletion failed half-way, but it also keeps a returning student's old rows
    while their new account exists. *Recommendation:* accept both. *Reason:* each keeps rows longer than "3
    years after your account is deleted", never shorter, and the second keeps a live account's rows safe
    without changing the purge.
12. **The 2026-11-21 changes (D18).** A build carries one key, so an account recorded below 2026-11-21 never
    sees those changes listed. *Recommendation:* if count (a) or (b) finds such an account and it is yours,
    accept the 2026-11-21 changes in writing before the tag, the way you accepted the 2026-11-21 terms; if it
    is not yours, hold the tag and email that account the 2026-11-21 changes, rather than adding a line to
    B2's key. *Reason:* one key per build cannot list them, and an email reaches only the account
    concerned without changing the build at the last moment.
13. **Migration 3 itself (D7), at the checkpoint.** Migration 3 makes disconnecting Gmail or a forwarded
    mailbox delete the decision records, as the published page says. It also retires the pin that records
    your 2026-09-29 ruling Q9 (a)(ii). If you decline it, the page is worded to the code instead, D17's line
    2 takes its other wording, and three page pins move. *Recommendation:* take it. *Reason:* your signed
    amendment D6 already decides it, and the alternative publishes, and asks every account to accept, a
    weaker promise than you signed.
14. **The one terms email (§8's Order, step 5).** *Recommendation:* one email, naming the change and
    "v0.4.2" but never a version date, sent once by whichever of B2's step 5 or C1's email step comes first.
    *Reason:* a merge that slips, and its restamp, then cannot make the email name a version that never
    ships.

Not yours to decide here: the lawyer's list already carries the by-kind access warning (D12) and
whether the ten-account views count as "improving a model" (D6). C1's reading of "applies to you" is c1
question 3.
