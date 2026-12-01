# v0.4.2: terms re-acceptance, C1 (design)

**Status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-c1-review.md`. Round 2, the last:
`docs/reports/2026-12-01-c1-rereview.md`, verdict **FAIL**, on N1 alone. N1's fix (Accept takes the terms key
from a server reply, D4, A4b, A4c) was applied afterwards as worded and has not been reviewed; it is the first of
Quinn's questions (§5, question 6). Open items applied as worded after the re-review; not reviewed again.

**Draft r1**, after the first review and a code fact-check, with the re-review's three items applied (§4).
**Size: Contract** (`app/src/account.rs`, the account function, the re-consent panel);
a plan with its fidelity ledger follows. **Release:** v0.4.2's second Contract PR, after the privacy bump B2; if
C1 is not ready, B2 ships alone and C1 takes the next number (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1199,
1202-1207`). **Sources:** the published terms (`site/terms.html:137`); the legal rewrite's C1 row
(`docs/specs/2026-11-17-legal-pages-rewrite.md:831, 901-903`); the v0.4.1 note's D15, which leaves the sign-up
version to C1 (`docs/specs/2026-11-19-v041-pricing-design.md:684-694`); two uncommitted drafts, cited by decision
because their lines still move: B2's (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md`, worktree
`v042-b2-spec`) and the rejoin lane's (`docs/specs/2026-12-01-rejoin-after-membership-ends-design.md`, worktree
`v042-rejoin-note`). Cites are to origin/main `d550ea45`. **Agents** (Quinn, 2026-12-01): `contract-engineer`,
`contract-reviewer` Opus 5.5 xhigh; `cloud-engineer`, `console-ui`, `test-writer`, `reviewer`, `integrator` Opus
5.5 high; `docs-keeper` Sonnet 5.5 high; `mechanical` Sonnet 5.5 medium; `planner` Opus 5.5 xhigh.

## 0. The gap, and three facts

Nothing asks an account about newer terms. The app reads only `privacy_version` from `GET /account/consent`
(`app/src/account.rs:1389-1393`), though the route returns `tos_version` too
(`cloud/supabase/functions/account/handler.ts:334-343`), and `POST` on an account that already consented moves
only privacy (`handler.ts:287, 318-332`). The terms promise (`site/terms.html:137`): for a material change, an
email "at least 14 days before the change applies to you, and Knowlu asks you to accept the new version, with
its date, before you go on"; "If you do not want the new terms, cancel; and if the change costs you money,
cancel and we will refund the rest of the period"; smaller changes "get a new date and nothing more"; a price
change follows its own notice rule. C1 builds the in-app ask. The email is C2 (v0.5.0, roadmap `:1096`), sent
by hand until then.

- **F1.** `TOS_VERSION` equals the terms page's Effective date and version line (`app/tests/ui_wizard.rs:307-316`)
  and the catalog's `TERMS_VERSION` (`price_catalog_test.ts:377-385`), and the page carries the catalog's version
  (`termsProblems`, `:368-374`). Every price change moves all three (`docs/reference/price-change.md:67-72`). So
  "below `TOS_VERSION`" cannot be the rule: it would re-ask on smaller changes and price changes. This departs
  from the rewrite's C1 row ("When the build's `TOS_VERSION` is later than the recorded one, the app asks",
  `2026-11-17-legal-pages-rewrite.md:831`), for this reason.
- **F2.** Today's privacy Accept already sends `TOS_VERSION` (`account.rs:1581`), behind a panel that shows only
  privacy lines. Every other sender follows the "I accept the terms and the privacy policy" box that both
  sign-in flows require (`app/static/js/wizard.js:25, 652, 668`; `js/carried/account.js:80, 133`), except the
  checkout retry (`account.rs:1345`). Today the retry runs only inside those flows (`account.js:204`;
  `wizard.js:715`), but the rejoin lane runs it from Settings, where nobody ticks a box (D9). So the retry never
  sends the new field (D4).
- **F3.** The panel never blocks the page (`js/carried/reconsent.js:4-7`). What waits while privacy is owed is
  the slot's cloud steps (`app/src/scheduler.rs:769-773, 918-996`) and the start controls (`js/kit.js:35, 48`).

## 1. Decisions

**D1. When an account is asked, and what it may do first.**
- *At launch:* the one status read a launch (`account.js:63-68, 298`; `reconsent.js:86-104`) also reads the
  terms, and raises the panel when either document or both are owed.
- *At sign-in:* the ticked box is the ask. A C1 sign-in records its `TOS_VERSION` on an existing account too
  (D4), so a returning student is not asked twice. The box's links open the published terms (`wizard.js:25`;
  `account.js:81`; `account.rs:678-688`), whose version line (`terms.html:48`) is that `TOS_VERSION`
  (`ui_wizard.rs:307-316`). The date is one link away, not on the box, as for privacy today; that reading joins
  question 3.
- *At each slot:* no panel, because a slot has no page. The existing check re-reads the account whenever the
  cache is not `Accepted`, and holds on a definite `Older` (`scheduler.rs:919-935`). A new ask version comes only
  with a new build, and a new build starts with a launch.
- *At the six-hourly check:* nothing. The housekeeping refresh (`scheduler.rs:1262-1270`) reads only the
  entitlement, because an ask version changes only with a build.
- *Before accepting,* an account may do exactly what one owing privacy may do today. Today's page works. The
  ways out stay free: Delete my data, Disconnect, Forget, Turn off email, and Manage subscription, which has no
  `data-start` (`pages/settings.js:69`). Start controls lock. `sync`, `coursework`, `ingest`, `grades`, `judge`
  and `mail` are named skips; `rank`, the backup and telemetry run. The engine's only gate stays the
  entitlement (`engine/src/entitle.rs`), and no cloud function refuses anything for consent.
- *How:* `privacy_gate` (`account.rs:1488-1494`) covers both documents and its cache gains the terms version, so
  its callers (`scheduler.rs:921`, `state.rs:229-233`, `mail/live.rs:184-204`, and the rejoin lane's R7 check,
  D9) keep their code. Two strings go neutral. The skip reason "privacy update not accepted" (`scheduler.rs:936,
  979`; `state.rs:220`) becomes "terms or privacy update not accepted". The lock line (`kit.js:35`) becomes
  "Accept the terms or privacy update to use this". Nothing matches on either string: `pages/home.js:71` tests
  only "(skipped:", and `carried/status.js:19-29` has no entry for it. The commands keep their names
  (`privacy_status`, `accept_privacy`), so no `generate_handler!` list changes.
- *Reason:* the terms say Knowlu asks "before you go on". The page already goes on (F3), so only the hold keeps
  that promise, as it keeps privacy's. One panel must mean one thing. Leaving the engine alone keeps `rank`,
  `surface` and `write` ungated, and keeps Q-GATE's rule that only a definite `Older` holds anything.

**D2. One panel, one press, two rows; `TERMS_CHANGES` and its one key.**
- **`TERMS_ASK_VERSION`**, new beside `TOS_VERSION` (`account.rs:24`): the version of the latest material change.
  Recorded terms that are earlier, null or not a `YYYY-MM-DD` day are owed. It is always `≤ TOS_VERSION`, so
  Accept, which sends `TOS_VERSION`, satisfies it. It moves only for a material change, with `TOS_VERSION` and to
  the same date; a smaller change or a price change leaves it alone (F1).
- **`TERMS_CHANGES`** in `reconsent.js`: one key, equal to `TERMS_ASK_VERSION`, read from the reply's
  `terms_current`. Its lines carry no "AI" and no typed year, the rules `PRIVACY_CHANGES` keeps
  (`app/tests/ui_account_privacy.rs:258-264, 266-276`), beside its one-key rule (`:227-234`). A student two
  changes behind sees only the latest lines, as with privacy.
- **The reply.** `privacy_status` (`account.rs:1561-1573`) adds `terms_current` (always `TERMS_ASK_VERSION`),
  `terms_recorded`, `needs_terms` and `needs_privacy`. `needs_accept` is either, and stays the one key that raises
  the panel (`ui_account_privacy.rs:217`); the two new flags choose its form.
- **Accept:** one press, one POST (D4), one read-back. It answers `ok` only when both read back at or past their
  ask versions. Otherwise the panel stays and shows today's privacy sentence (`account.rs:1364`) if privacy was
  not recorded, or else "the account service did not record the terms update". Its reply keeps today's keys,
  `{ok, error, recorded}`, with `recorded` still privacy's, because the panel reads only `ok` and `error`
  (`reconsent.js:112-122`).

*The text*, word for word. {K} and {P} come from the reply (`terms_current`, `current`) and are never typed, as
line 1 is today (`reconsent.js:58-61`).

| Part | Terms and privacy owed | Terms only | Privacy only |
|---|---|---|---|
| Heading | Our terms and privacy policy changed | Our terms changed | Our privacy policy changed (today, `reconsent.js:68`) |
| Line 1 (the polite live region) | Knowlu's terms changed on {K}, and its privacy policy on {P}. | Knowlu's terms changed on {K}. | Knowlu's privacy policy changed on {P}. (today, `:60`) |
| What changed | `TERMS_CHANGES[K]`, then `PRIVACY_CHANGES[P]` | `TERMS_CHANGES[K]` | `PRIVACY_CHANGES[P]` |
| Hold line | Until you accept, Knowlu keeps today's page and your calendar up to date, but does not sync, import or read anything else new. | the same | the same |
| Leave line | If you do not want the new terms, cancel your subscription in Settings → Membership, or delete everything in Settings → Delete my data. | the same | To leave instead, use Settings → Delete my data. |
| Links | Read the terms. Read the privacy policy. | the same | Read the privacy policy. |

After the links comes today's "Today's page is underneath and still works." (`reconsent.js:37`), so the privacy
link sits right before it in every form, as `ui_account_privacy.rs:385` pins. Then come the error line, Settings
and Accept, with no way to dismiss (`:174-189`). The privacy hold and leave lines are B2 D17's last two lines, by
their text: "Until you accept, Knowlu keeps today's page …" and "To leave instead, use Settings → Delete my
data." (today `reconsent.js:31-32`). They move out of `PRIVACY_CHANGES` into fixed strings, so a table holds only
what changed; T1 re-checks both against B2 as merged. Settings still opens Data and privacy (`:187`); Membership
is on the same page (`settings.js:57, 67`). The leave line names the section, not the Manage subscription button,
which a tester or an account with no subscription does not see (`settings.js:179`); for them the way out is
Delete my data.

*The first key* is [B2 DATE] (D9). Its three lines are [NEW], drawn from B2 D12's table:
1. "Homework sites and your school's course site are described by kind, not by name."
2. "The terms now say that your homework-site password goes from your computer to that site and nowhere else."
3. "The email before your first charge after a trial is described as coming about 3 days ahead, not at least
   3 days."

A later change that costs money carries a line saying that cancelling refunds the rest of the period.
*Reason:* the student meets both as one panel (roadmap `:1204`); the threshold is separate because of F1; one
key, for privacy's reason (roadmap `:517-520`).

**D3. What "decline" means.** There is no Decline button. The terms define declining as cancelling, with a
refund of the rest of the period if the change costs money (`terms.html:137`). The leave line names both ways
out, and both work while the terms are owed (D1). Until the student acts, the server keeps the old version and
the hold stands. A tester (`terms.html:63`) has no subscription and leaves by deleting. A refund is made by hand
(the cloud README's "A refund by hand", `HANDOFF.md:110`). *Reason:* a button must do something the terms define.

**D4. What the server records; the server says which version an account holds.** `GET /account/consent` is
unchanged. `POST` takes one optional field, `terms_accepted`:
- *Checked first, on every path:* the field is absent or `true`, or the request is a 400. With `true`, the
  `tos_version` sent must be a real day (`isIsoDate`, `handler.ts:300-305`). Both checks sit beside today's
  length and tomorrow checks (`handler.ts:269-286`), before any read or write. A first consent
  (`handler.ts:288-297`; `index.ts:206-239`) then writes exactly as today.
- *Absent:* today's behaviour, exactly. The L4 tests (`handler_test.ts:976-1119`) pass unchanged.
- *`true`, on an account that already consented:* one read of the recorded pair, then both decisions, then the
  writes, so every 400 comes before the first write. Privacy keeps today's rule (later and a real day, else the
  silent 200 or the 400, `handler.ts:318-332`), but its early return (`:321`) no longer ends the request: with
  privacy equal and terms later, the terms are still written. A terms version that sorts after the recorded one
  (null counts as older) moves `accounts.tos_version` forward, stamps `tos_accepted_at`
  (`20260910000100_accounts.sql:15-16`), and inserts one `consents` row: kind `tos`, the version, `subject_hash`
  as today, `accepted_at` by default, no `ip` and no `price_cents`. That is the later-privacy row's shape
  (`index.ts:258-263`). The tomorrow rule already covers both versions (`handler.ts:283-286`).
- *Where the write lives:* a new dependency, `recordLaterTerms`, beside `recordLaterPrivacy` in `Deps`
  (`handler.ts:52-85`) and in `index.ts`, never inside `index.ts`'s `recordLaterPrivacy` block, whose text pin
  forbids `tos_version`, `tos_accepted_at` and `"tos"` there (`handler_test.ts:1116-1118`). Its PATCH carries its
  own forward-only filter, `or=(tos_version.is.null,tos_version.lt.<v>)`, as privacy's does (`index.ts:248-257`).
  The test helper `deps()` gains it, rejecting unless a test asks for it, as `recordLaterPrivacy` does
  (`handler_test.ts:6-47`, `:44`).

In the app, `record_consent_at` (`account.rs:1264-1267`) gains `terms_accepted: bool` and sends the key only when
it is `true`:
- the two sign-ins (`:623`, `:1648`) pass `true`: the box was just ticked (F2);
- the checkout retry (`:1345`) passes `false`. The retry exists for a first consent's 18+ row (`:1341-1344`),
  which ignores the field, so nothing is lost, and a checkout from Settings (the rejoin lane, D9) can never
  record terms;
- Accept (`:1581`) passes `true` only when a server reply says the terms are owed, never from the file. It makes
  its own `GET /account/consent` before the POST, through `consent_status_at` (`:1376`), the one read the route
  pin allows (`app/tests/account.rs:1387-1389`), and sends the key when that reply's terms sort before
  `TERMS_ASK_VERSION` (or are null or not a day, D2's rule). This is the rule the gate already keeps: the reply
  decides, never the write (`read_privacy`, `:1519-1522`; `refresh_privacy`, `:1543-1547`; pinned with
  `privacy.json` a directory and then a read-only file, `app/tests/account.rs:2085-2118, 2120-2155`). So a
  privacy-only Accept never moves the terms past a smaller change or a price change the panel did not show (F1),
  and a student whose `privacy.json` cannot be written is not held for good. A first read that fails is Accept's
  answer, and nothing is posted. It costs one request and changes no command signature.

`consent_status_at` reads both keys; a 2xx that lacks either as a string or a null is unreadable, never "none"
(today's privacy rule, `:1370-1394`). The cache is written only from server replies (`:1396-1401, 1575-1590`).
*Reason:* the field keeps old builds honest (F2). An Accept from v0.4.1 or a B2-only build can never be recorded
as terms, and no new build records terms the student was not shown. Nothing new is kept.

**D5. Old and new builds against old and new servers.**
- *Old build, new server:* it sends no field, so it gets today's behaviour, and `GET` keeps the two keys old
  builds read by name (`account.rs:1389`). An old build never asks about terms. Its account keeps its version
  until a C1 build, brought by the updater, asks it or signs it in. Checkout already refuses the oldest builds
  (`monthly` or `academic_year` answers 409, `billing-checkout/handler.ts:275-277`). For every other build it
  records the server's current version: the offer's version must equal the catalog's (`:291-293`), and it goes
  into the `auto_renew` row (`:347-355`). C1 refuses no build: that would stop a subscriber's service because
  of their build, not their choice. Checkout never moves `accounts.tos_version`.
- *C1 build, old server:* the old function ignores the field, so Accept would read back the old terms and the
  student would be held behind an error. So the function reaches each project first: staging before the live
  proof, production before the tag. Deploying it early is safe, because without the field it behaves as today.
- *D15's server-named sign-up version:* declined. Sign-up keeps recording the build's `TOS_VERSION`. An account
  made on an older build is asked by its first C1 build, and checkout records the current version before any
  charge. A server-named version would need panel lines sent from the server.

**D6. The existing subscriber, and notice.** A material change needs the email at least 14 days before it
"applies to you". C1 reads that as the moment the account accepts, because until then the server holds the old
version. Three rules follow, kept by the main session (T7):
- **The email** goes to every account below the new `TERMS_ASK_VERSION` at least 14 days before the tag that
  carries it: by hand until C2, and on production today to Quinn (ruling 48; B2 D12). The terms text is final
  when it goes out.
- **The page publishes only with that tag**, never earlier through `site.yml`, which can publish the terms
  without a release (roadmap `:698`; v0.4.1 question 14, `2026-11-19-v041-pricing-design.md:1296-1297`). Price
  changes and smaller changes keep `site.yml`. B2's page publishes only with the tag anyway (B2 D18).
- **The count.** Immediately before the tag, one read-only production count: accounts whose `tos_version` is null
  or sorts before `TERMS_ASK_VERSION` and whose `created_at` (`20260910000100_accounts.sql:14`) is later than the
  email. It must be zero. Otherwise those accounts get the email and the tag waits 14 days after it. Counts only.

What no count can see: an account made after the tag on an install not yet updated records the old version, with
the new page already behind its box (`open_policy` opens knowlu.com, `account.rs:684`), and is asked when the
updater brings C1. That case joins question 3. A price change keeps its own 7-to-30-day rule (`terms.html:81`)
and re-asks nobody. The panel asks and the hold waits for Accept. Nothing takes today's page, the vault, the ways
out or the subscription. A subscriber who neither accepts nor cancels pays for a held service, and the leave line
says how to stop.

**D7. No migration.** The columns and the `tos` kind exist (`20260910000100_accounts.sql:15-16, 40`), and the
function writes as the service role (`account/index.ts:76`; `_shared/db.ts:122-127`). B2 D13's check (a row has
a closing date exactly when it has no account) holds for C1's rows, which always carry an account.
`privacy.json` gains `recorded_terms`, a version date, and `PrivacyCache` (`account.rs:1402-1407`) gains the
field, so every literal of it changes (D8). An old file does not read (`account.rs:1412-1428`), so it counts as
`Unknown`, holds nothing, and is rewritten at the next read.

**D8. Tests, pins and the live proof.**
*Server, first* (T2, in `account/handler_test.ts` beside `:976-1119`):
- S1a. Privacy equal, terms later, with the field: one `recordLaterTerms` call and no `recordLaterPrivacy`.
- S1b. Both later, with the field: one of each.
- S2. Terms equal or older, with the field: no terms write; privacy as today.
- S3. Terms later **without** the field: no terms write. This is the old-build case.
- S4. 400 and zero writes for: a field value other than `true`, on the first consent too; with the field, a
  terms value that is not a real day, whether privacy is later or not; and terms later and valid with privacy
  later and not a day.
- S5. A first consent with the field writes today's three rows and calls no `recordLaterTerms`.
- S6. `GET` keeps exactly two keys.
- S7. `index.ts`'s `recordLaterTerms` block is pinned by its text, as `:1089-1119` pins privacy's: one
  forward-only PATCH on `accounts` that sets exactly `tos_version` and `tos_accepted_at`, one `tos` row with no
  `ip` or price, and no `privacy_version`, `age_attested_at`, `"privacy"` or `"age_18"`.

*App, red first:*
- A1 (T3, `app/tests/account.rs`, beside `:1690-1721`): `Accepted` only when both are at or past their ask
  versions. Terms that are earlier, null or not a day are `Older`. No `recorded_terms`, or another account's
  cache, is `Unknown`.
- A2 (T1, `ui_account_privacy.rs`): `TERMS_ASK_VERSION` is a real day and `≤ TOS_VERSION`.
- A3 (T3, beside `:1316-1328`): `record_consent_at` with `true` sends `"terms_accepted":true`, with `false` no
  key; a reply without `tos_version` as a string or a null is unreadable (beside `:1652-1675`).
- A3b (T3): the checkout retry's body has no `terms_accepted`. `:1530-1534` already compares that body whole,
  with no such key, so it stays word for word and the PR names it as this pin.
- A4 (T3, beside `:1776-1830`): Accept is `ok` only on a read-back that holds both; privacy's sentence first,
  then the terms sentence (D2); the cache is written from the read-back; the reply keeps its three keys.
- A4b (T3): an Accept whose first read says the terms are owed sends the key; one whose first read holds terms
  at `TERMS_ASK_VERSION` sends none, whatever `privacy.json` holds; a first read that fails posts nothing.
- A4c (T3, beside `:2073-2083`, the Accept test that already makes `privacy.json` a directory): with
  `privacy.json` a directory and the terms owed, one Accept sends `"terms_accepted":true` and answers `ok`.
- A5 (T1, beside `ui_account_privacy.rs:278-290`): every `privacy_status` reply carries
  `"terms_current": TERMS_ASK_VERSION`.
- A6 (T1): one `TERMS_CHANGES` key, equal to `TERMS_ASK_VERSION`; no typed year, no "AI" (a twin of
  `changes_table`, `:29-32`, which reads only `PRIVACY_CHANGES`).
- A7 (T1): the headings, the forms of line 1, and the hold and leave lines, word for word; a terms link only
  when the terms are owed; the privacy link last in every form; no dismiss (`:174-189`).
- A8 (T1): `set-portal` joins the ways out that never lock (`:326`).
- A9 (T1): the new skip reason (`app/tests/scheduler.rs:2693, 2972, 2980, 2989`) and the new lock line.

*Retargeted, each named in the PR,* so no pin is read as weakened by accident:
- `app/tests/account.rs` (T3): `:1317-1328` (the new argument, A3); `:1634-1646` (`consent_status_at` answers
  both versions); `privacy_cache` (`:1567-1568`) and the `:1756` literal gain `recorded_terms`, at
  `TERMS_ASK_VERSION` unless a test says otherwise, so every existing gate case keeps its answer; `:1723-1743`
  (four keys and nothing else); `:1968-1982` (the whole `privacy_status` reply, with the four new keys).
  Accept's first read (D4) comes before the POST, so each Accept test's loopback gains that reply first and its
  request indices and counts move by one: `:1781, 1785-1789`; `:1806`; `:1824-1826` (a refused POST now follows
  one read, so two requests, and the cache is still left as it was); `:1996, 2004`; `:2076-2078`.
  **Unchanged by design:** `:1530-1534` (A3b); `:1784`, `:1827` and `:2003` (Accept's reply keeps its keys);
  `:1788` (its first read is `consent_reply`, terms at `TOS_VERSION`, so no key is sent, A4b); `:1387-1389`
  (Accept's first read goes through `consent_status_at`); `:2138` (it reads named keys). The loopback replies
  (`consent_reply`, `:1572-1574`) already carry `tos_version` at `TOS_VERSION`, so they read as terms accepted.
- `app/tests/scheduler.rs` (T1): `set_privacy` (`:2778-2785`) writes `recorded_terms` at `TERMS_ASK_VERSION`,
  so each held test is held by privacy alone, as today. The rig serves no consent replies (`:2682-2687`), so no
  reply changes.
- `app/tests/mail_window.rs` (T1): the `PrivacyCache` literal at `:155-157` gains `recorded_terms` at
  `TERMS_ASK_VERSION`.
- `app/tests/ui_account_privacy.rs` (T1): `:272-275` keeps "the key is the reply's `current`" and "no
  `Object.keys` fallback", adds both for `TERMS_CHANGES` keyed from `p.terms_current`, and pins each form of
  line 1 as built from the keys, never typed. `:343` reads the fixed leave strings, and both leave forms must
  name "Settings → Delete my data". **Unchanged:** `:179` and `:385`, because every form keeps the privacy link.
- `app/tests/membership.rs` (T1), only if the rejoin lane lands first (its §4; `unverified` until it merges):
  every loopback reply to `GET /account/consent` must carry `tos_version` beside `privacy_version`, as
  `consent_reply` does (`app/tests/account.rs:1572-1574`). A reply without it is retargeted to carry it at
  `TERMS_ASK_VERSION`; one at `TOS_VERSION` already reads as terms accepted and stays. Without the key, D4 reads
  the reply as unreadable, and `checkout_sends_nothing_unless_the_privacy_read_is_accepted` gets an error where it
  expects `Older` and R7's sentence.

*The fixture harness* (T4): `scripts/ui-fixture/serve.py:87`, `make_base_courses.py:74` and `checks/t17.py:180`
give `privacy_status` the four new keys (privacy owed, terms not, where today's answer is owed), and the
envelopes those scripts write are regenerated, never edited by hand (`scripts/ui-fixture/README.md:49-56`).
`checks/t20.py:207` stays, because its set draws the privacy-only form.

*Live proof* (main session, staging, scratch profiles and vaults, DOM only):
1. Deploy the function from the PR head.
2. Make a scratch account on the v0.4.1 build, which records 2026-11-21 for both, and start the C1 build. After
   the week-setup sheet closes (`docs/reports/2026-11-27-v041-s1-managed-payments.md:96`), the panel shows "Our
   terms and privacy policy changed". Before Accept: Sync now is locked with "Accept the terms or privacy update
   to use this", and one slot shows the row `sync (skipped: terms or privacy update not accepted)`. Then one
   Accept; the next slot syncs; a relaunch shows nothing (roadmap `:1211`).
3. A second scratch account, also made on the v0.4.1 build, accepts privacy on a build of `main` after B2 and
   before C1, which sends no field. Staging still shows its terms at 2026-11-21, which is the old-build check. On
   the C1 build, before Accept: the panel "Our terms changed" and the same skip row. Accept.
4. Read-only: each account has one new `tos` row at [B2 DATE], with no IP.
5. Clean up.

After the tag, read-only on production: Quinn's two accounts at terms [B2 DATE] (question 2).

**D9. The order with B2, and the rejoin lane.**
- B2 merges first and C1 branches after it; the two are never open side by side (roadmap `:1206`; B2 D12).
  They share `account.rs` and `reconsent.js`. The account function is C1's alone (B2 D12, D13).
- *C1 assumes* that `TOS_VERSION`, the page and `TERMS_VERSION` are at [B2 DATE] (B2 D12), so
  `TERMS_ASK_VERSION` and the key are [B2 DATE] (question 1). It assumes `PRIVACY_CHANGES` holds B2's one key,
  ending with the hold line and the leave line in B2 D17's words (today `reconsent.js:31-32`); C1 moves those two
  lines (D2). It assumes B2 D13's check (D7).
- *Same tag:* B2 D12's hand-recording of Quinn's terms is not needed; Quinn accepts in the app (question 2). B2
  D12's count gate, which guards a terms version reaching a second person without C1, is replaced by D6's notice
  count, run immediately before the tag.
- *C1 slips:* B2 ships with its gate and its hand-recording. C1 follows at [B2 DATE] and asks only the accounts
  B2 D12 calls "the window left" (made on v0.4.1 after B2's last count); D6's count before C1's tag gets them
  the email first.
- *B2's terms half is pulled:* if B2 D12's count takes it out, or B2's terms revert (its T7) merges,
  `TOS_VERSION` is 2026-11-21 when C1 branches, and C1's key and lines would describe a change that never
  shipped. C1 then carries B2 D12's terms sentences, version tie and terms pins itself, word for word, with C1's
  merge date in place of [B2 DATE] for `TOS_VERSION`, the page, `TERMS_VERSION`, `TERMS_ASK_VERSION` and the
  key, and the three lines stand. The files join T3
  (`site/terms.html`, `cloud/supabase/functions/_shared/price_catalog.ts:94`, the terms pins in
  `engine/tests/site.rs`), the files B2 gives `contract-engineer` for its revert. B2 D12's deploy order (page,
  then the billing functions) and D6's rules apply. Question 5.
- *C1 first:* `TERMS_ASK_VERSION` would be 2026-11-21, which both production accounts hold
  (`HANDOFF.md:94-96`). C1 would ask nobody but would still need lines for that key. B2 would then move the
  constant and the key, with its terms lines, write its table without the hold and leave lines, and drop its
  hand-recording. That works, but B2 first keeps each PR to its own subject.
- *The rejoin lane* (v0.4.2 finding 4, `HANDOFF.md:110`) adds `membership_checkout` in a new module,
  `app/src/membership.rs`, which calls `checkout_url_at` unchanged from Settings and does not edit `account.rs`
  (its R6, R7). With D4, that retry sends no `terms_accepted`, so the path can never record terms, whatever its
  own check does. Its check (a fresh `refresh_privacy` must read `Accepted`) holds while terms are owed too,
  because C1 widens the gate (D1). Its refusal sentence becomes "Accept the terms or privacy update first, then
  choose a plan." in whichever PR lands second. If that is C1, T5 edits the sentence and T1 its pin (the file
  names come from the lane's draft: `unverified` until it merges).

## 2. What must not break

- VISION and the overriding rules: nothing new is collected (no IP on `tos` rows), no code names an account,
  and no engine file changes, so no frozen reference is touched.
- Old builds: no field means today's behaviour, and `GET` keeps its two keys.
- No terms recorded that the student was not shown: the checkout retry never sends the field, and Accept sends it
  only when the account service, read just before the POST, says the terms are owed, which is when the panel
  shows them (D4).
- The engine gates on entitlement only. `rank`, `surface` and `write` are never gated, skips stay named at exit
  0, and only a definite `Older` holds anything.
- One `PRIVACY_CHANGES` key, equal to `PRIVACY_VERSION` (roadmap `:1214`). One `TERMS_CHANGES` key, equal to
  `TERMS_ASK_VERSION`, which is `≤ TOS_VERSION`; `TOS_VERSION`, the page and `TERMS_VERSION` stay equal. A price
  change re-asks nobody.
- A material terms change publishes only with the tag that carries its ask version, after the email and a zero
  count (D6).
- The panel has no dismiss, takes line 1 from the reply, never hides the page (`ui_account_privacy.rs:424-435`),
  and always names a way to leave (`:343`, retargeted). The ways out stay free, Manage subscription included.
- Consent rows survive deletion, stripped (`handler_test.ts:807-822`; `index.ts:119`).
- No new Tauri command.

## 3. Tasks

T1's and T3's tests come first, red; then T2 to T5 touch disjoint files and run in parallel.

| Task | Agent (model, effort) | Files | Why |
|---|---|---|---|
| T1 | `test-writer` (Opus 5.5, high) | `app/tests/ui_account_privacy.rs`, `app/tests/scheduler.rs`, `app/tests/mail_window.rs`; if C1 lands second, the rejoin lane's `app/tests/membership.rs`: its R7 pin (D9) and its consent replies (D8) | A2, A5-A9 and their retargets (D8), red first |
| T2 | `cloud-engineer` (Opus 5.5, high) | `cloud/supabase/functions/account/handler.ts`, `index.ts`, `handler_test.ts` | `cloud/` is its area; S1a-S7 first |
| T3 | `contract-engineer` (Opus 5.5, xhigh) | `app/src/account.rs`, `app/tests/account.rs`; the D9 contingency's files only if B2's terms half is pulled | Contract work: A1, A3, A3b, A4, A4b, A4c and the `account.rs` retargets red first, then the code. v0.4.1 gave this test file to the same agent (`docs/plans/2026-11-19-v041-pricing-plan.md:232`) |
| T4 | `console-ui` (Opus 5.5, high) | `app/static/js/carried/reconsent.js`, `app/static/js/kit.js` (the lock line), `scripts/ui-fixture/serve.py`, `make_base_courses.py`, `checks/t17.py`, and the envelopes they regenerate | The panel and its harness |
| T5 | `mechanical` (Sonnet 5.5, medium) | `app/src/scheduler.rs:773` (the doc comment), `:936, 979`, `app/src/state.rs:220`; the rejoin lane's R7 sentence if C1 lands second (D9) | Specified string edits, held by T1's pins |
| T6 | `docs-keeper` (Sonnet 5.5, high) | `docs/reference/app.md:232-265` (the reply's keys, `privacy.json`'s four keys, the skip string, D6's notice rules), `docs/reference/price-change.md` step 2 (a price change never moves `TERMS_ASK_VERSION`), `HANDOFF.md` | Documents only. Starts once the site-environment lane's documents are on `main` (its `docs-keeper` step, after its D7, which runs before B2 merges: `docs/specs/2026-12-01-site-environment-design.md`, worktree `v042-site-env`, D7 step 2 and Files), and rebases on them, because both edit `price-change.md` |
| T7 | main session | none | The staging deploy, the live proof, the email and the pre-tag count (D6), production's function before the tag, the reads after it |
| Review | `contract-reviewer` (Opus 5.5, xhigh); `reviewer` (Opus 5.5, high) | the `app/src/account.rs` and `app/tests/account.rs` diffs; the rest | Reports go in `docs/reports/` |
| Merge | `integrator` (Opus 5.5, high) | the squash merge, after B2's | The merge train |

**Order:** Quinn's answers; T1 and T3's tests; T2-T5; T6, once the site-environment lane's documents are on
`main`; the reviews; the staging proof; the merge; production's function; the count; the tag; the production
read. The email may go once B2 has merged, because the terms text is final then (B2 restamps its date before its
merge, B2 D18), so it need not wait for C1's merge. The tag waits for the later of C1's merge and 14 days after
the email.

## 4. The reviews: what was done

Review (`docs/reports/2026-12-01-c1-review.md`):
- **I1** applied. `record_consent_at` gains a bool; the checkout retry passes `false` (D4). A3b is the existing
  whole-body pin `app/tests/account.rs:1530-1534`, which already expects no key, so no new test is written. F2's
  last clause is rewritten, and D9 names the rejoin lane and its refusal sentence.
- **I2** applied. D6 has three rules (the email to every account below; the page only with its tag; the pre-tag
  count by `created_at`), D9's "Same tag" keeps the count in that form, T7 runs it, and question 3 carries it. Also
  added: the one case no count can see (a sign-up after the tag on an old install), in D6 and question 3.
- **I3** applied, with two corrections. T1 adds `app/tests/mail_window.rs`, and D8 lists every retargeted pin.
  Not applied as worded: the consent mocks need no change, because `account.rs`'s `consent_reply` (`:1572-1574`)
  already carries `tos_version` and the scheduler rig serves no replies (`scheduler.rs:2682-2687`); its
  `set_privacy` literal changes instead. The cited lines had moved: the `fillReconsent` pins are
  `ui_account_privacy.rs:272-275`, and the leave-line pin is `:343`.
- **M1** applied: D4 checks the field and the terms day first, splits the privacy early return off, and writes
  last; S1 is split into S1a and S1b; S4 asserts zero writes.
- **M2** applied: line 1 is reworded to what B2 changes; the moved lines are cited by their text, and T1
  re-checks them against B2 as merged.
- **M3** applied: step 2 shows the lock line and the skip row before Accept; step 3 makes its account on v0.4.1
  and shows the terms-only panel and the skip row.
- **M4** applied: the leave line names Settings → Membership, not the button, and D2 says why.
- **M5** applied on the safer side: `app/tests/account.rs` moves from T1 to T3 (`contract-engineer`), as v0.4.1
  did, and `contract-reviewer` reads its diff.
- **M6** applied: F1 names its departure from the rewrite's C1 row; D1 names the six-hourly check.
- **M7** applied: D1 says the box's links open the page with the version line; question 3 carries the reading.
- **M8** applied: T6 covers `app.md:232-265`.

Fact-check, wrong citations:
- **The L4 test ranges** corrected to `handler_test.ts:976-1119` and `:1089-1119`; D4 now places the terms
  write outside the `recordLaterPrivacy` block because of `:1116-1118`.
- **F1's ties** corrected: `ui_wizard.rs:307-316` (the page), `price_catalog_test.ts:368-374` (the catalog and
  the page) and `:377-385` (the catalog and `TOS_VERSION`).
- **D2's rule cites** corrected: `:227-234` one key, `:258-264` no "AI", `:266-276` no typed year.
- **T6's range** widened to `app.md:232-265` (as M8).

Fact-check, missing items:
- **The equal-privacy early return** applied (as M1).
- **The terms write's place** applied: a separate `recordLaterTerms` dependency with its own S7 pin, and the
  `deps()` helper gains it.
- **The app pins** applied in D8's retargeted list. Six of the pins named stay unchanged by design:
  `account.rs:1532-1533` (I1), `:1784`, `:1827` and `:2003` (Accept's reply keeps its keys), `:1788` (no cache,
  no key) and `ui_account_privacy.rs:385` (the privacy link stays in every form; the terms-only form's links line
  gains it for this reason).
- **The `PrivacyCache` literals** applied: `mail_window.rs` joins T1, and every literal carries
  `TERMS_ASK_VERSION`.
- **The fixture harness** applied: T4 updates its three sources and regenerates the envelopes; `t20.py:207` stays.
- **Finding 4's checkout caller** applied (as I1).
- **B2's gate pulling the terms half** applied: D9 has the branch, and question 5 asks it.
- **The hidden Manage subscription button** applied (as M4).

Added by this revision, not asked: **A4b.** Accept sends `terms_accepted` only when the cached answer says the
terms are owed, so a privacy-only Accept cannot record a terms version moved by a price change or a smaller change
the panel never showed. It was found while applying I1. The re-review should start here.

### Cross-document read

Read against the rejoin lane's note and the site-environment note (both r2 drafts, in their own worktrees):
- **The rejoin lane's consent replies** applied. D8's retargeted list gains `app/tests/membership.rs`, and T1
  takes it. If the rejoin lane lands first, every consent reply there carries `tos_version` at
  `TERMS_ASK_VERSION`. A reply at `TOS_VERSION` already counts as accepted and stays. This keeps its
  older-privacy case reading `Older`, not unreadable. The rejoin note's own half (every consent reply carries both
  keys, as `consent_reply` does at `app/tests/account.rs:1572-1574`) is for that note to make.
- **Publishing a terms change without a tag** applied on this side. T6 and the Order line start T6 only once the
  site-environment lane's documents are on `main` (they follow its D7, which runs before B2 merges), and T6
  rebases on them, because both edit `price-change.md`. D6 stands: a material change publishes only with its tag,
  if Quinn takes question 3. The site-environment note's D4 is the one that has to say the same.

### Re-review: what was done

Re-review (`docs/reports/2026-12-01-c1-rereview.md`, FAIL on N1 alone). Applied as worded after it, and not
reviewed:
- **N1** applied as the reviewer's option (a). D4: before its POST, Accept makes one `GET /account/consent` and
  sends `terms_accepted` when that reply says the terms are owed, never from `privacy.json`. A4b now reads that
  reply, and A4c is added beside `app/tests/account.rs:2073-2083`. The reviewer's cites hold
  (`account.rs:1519-1522, 1543-1547`; `app/tests/account.rs:2085-2118, 2120-2155`). The fix needed these
  consequences, now written in: the read goes through `consent_status_at`, the only read the route pin allows
  (`app/tests/account.rs:1387-1389`); a first read that fails posts nothing; each Accept test's loopback gains one
  reply, so its request indices and counts move by one (D8); §2's line and T3's row follow.
- **N2** applied: T5 also covers the doc comment at `app/src/scheduler.rs:773`.
- **N3** applied: the Order line lets the email go once B2 has merged, and the tag waits for the later of C1's
  merge and 14 days after the email.
- **Roles:** `docs-keeper` is Sonnet 5.5 at high and `mechanical` is Sonnet 5.5 at medium (the Agents line, T5,
  T6), as the 2026-12-01 role map has them.
- **Quinn's questions** move to §5, the last section. Questions 1 to 5 keep their numbers, because the B2 and
  site-environment drafts cite questions 1, 2 and 3. N1 is question 6 and is listed first; N2 and N3 are
  question 7.

## 5. Questions that are Quinn's

The numbers are kept because the B2 and site-environment drafts cite questions 1 to 3. Question 6 comes first
because the second review failed on it.

- **Question 6. Accept takes the terms key from a server reply, not from `privacy.json` (D4, A4b, A4c).** The
  second review failed on this alone (N1). As r1 drafted it, Accept decided from the file. A student who owed the
  terms and whose `privacy.json` could not be written would stay held, and nothing on screen would point to the
  file. The fix is the reviewer's option (a): one `GET /account/consent` before Accept's POST, the key sent when
  that reply says the terms are owed, and pin A4c. It was applied afterwards as worded and has not been reviewed.
  The other option, (b), passes the panel's `needs_terms` to Accept as a command argument.
  *Recommendation:* take (a) as applied, before T3 starts. *Why:* it keeps this file's own rule that the reply
  decides, never the write, and adds no command argument.
- **Question 1. Is B2's terms version a material change?** It weakens "at least 3 days" to "about 3 days", and
  rewrites by kind what Knowlu may do in your accounts. If it is a smaller change, `TERMS_ASK_VERSION` stays
  2026-11-21, C1 asks nobody, and no 14-day email is owed. *Recommendation:* yes, so C1's first ask is B2's
  terms. *Why:* "at least 3 days" becoming "about 3 days" weakens a notice promise, and B2 D12 already assumes it
  is material.
- **Question 2. If C1 rides v0.4.2's tag with B2, do you accept B2's terms in the app rather than by hand?** As
  drafted, B2 D12 records your two accounts by hand in the SQL editor. In the app, D6's notice count takes the place
  of B2's count gate. If C1 slips, B2 D12 stands. *Recommendation:* in the app. *Why:* it is the honest path, and
  it proves C1 on production.
- **Question 3. "Applies to you", and the notice (D1, D6).** C1 reads it as the moment an account accepts. That
  reading has three consequences:
  - the email goes to every account below the new ask version at least 14 days before the tag;
  - a material change publishes only with that tag. That narrows your 2026-11-21 answer to v0.4.1 question 14
    (terms publish through `site.yml`) to price changes and smaller changes;
  - a production count right before the tag must be zero.

  The reading must also cover two cases. A returning student's sign-in box records the new version, with its
  date one link away. An account made after the tag on an install not yet updated is asked without the email,
  with the new page behind its box. *Recommendation:* accept all of it, and put the reading and both cases on the
  lawyer's list. *Why:* it is the only reading under which the 14 days can be counted and enforced, and the
  site-environment note's D4 already defers to it.
- **Question 4. The words (D1, D2, D9):** the panel's table, the three terms lines, the two neutral strings and
  the rejoin lane's refusal sentence. *Recommendation:* take them as written. *Why:* they match B2's text, keep
  the panel's rules (no "AI", no typed year), and the leave line works for testers.
- **Question 5. If B2's count gate takes its terms half out (D9), does C1 carry it?** The terms change and its
  ask would then ship in one PR, under D6's rules. *Recommendation:* yes. *Why:* otherwise C1 ships an ask with
  nothing to ask, and still needs lines for a 2026-11-21 key that no account owes.
- **Question 7. N2 and N3, applied after the re-review as worded and not reviewed.** T5 also edits the doc
  comment at `app/src/scheduler.rs:773` (N2). The email may go once B2 has merged, and the tag waits for the
  later of C1's merge and 14 days after the email (§3's Order, N3). *Recommendation:* keep both. *Why:* each is
  one line, and neither changes what the app does.
