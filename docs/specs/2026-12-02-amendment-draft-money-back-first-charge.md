# Amendment draft: the money-back guarantee covers an account's first yearly charge only (r2, 2026-12-02, signed 2026-12-02)

**Status, 2026-12-02.** Signed by Quinn ("I sign the money-back amendment as worded"), with the full wording in front of them. The same day
Quinn ruled that work on the terms, the privacy page and wording stops until one pass before the pilot: "going forward, can we
just forget about terms of service, privacy policy, and specific wording? ... Then, before the pilot, we can work out what
needs to be updated." So this amendment's entry into the cloud design and every consequence in §7 (the terms page, the
catalog line, the homepage line, VISION, the README check, the four notes) wait for that pass. Until then the published
terms stand as they read.

**Status.** This is a draft for Quinn's signature. Round 1's review (`docs/reports/2026-12-02-money-back-draft-review.md`,
FAIL) and its fact-check are applied in r1; "What round 1 changed" lists each. Round 2's re-review
(`docs/reports/2026-12-02-money-back-draft-rereview.md`, PASS) and Quinn's answers of 2026-12-02 are applied in this r2;
"What round 2 changed", at the end, lists each. Quinn took every recommendation but question 4's, and the guard's
notice line takes the guard plan's words (§6). Quinn signs the final text in a separate step (§8). It edits no signed or published file. The signed
rule (the cloud design's P12) and the published terms (version 2026-11-21) stand until Quinn signs and a release
carries the change. **Size:** Contract, because it touches money, the terms and a release. **Where it lands:** in the privacy bump B2's one terms
version in v0.4.2 (question 2, taken; §5). **Cites** are `path:line` as read
in this worktree, which was cut from `origin/main` on 2026-12-02. The guard, rejoin and B2 notes are on `main`. The C1 note is read in its
own worktree (`.claude/worktrees/v042-c1-spec`, `docs/specs/2026-12-01-v042-terms-reacceptance-design.md`). "Cloud
design" means `docs/specs/2026-09-09-knowlu-cloud-design.md`. A step marked **[Quinn's word]** waits for Quinn. Nothing
delegated runs on Fable.

## 1. The ruling (Quinn, 2026-12-02)

Quinn's words, as the dispatch for this draft records them (the session's record; not in the repository):

> "I don't think they should be able to get their money back once every 12 months. Just the 30-day guarantee"

Offered three choices, Quinn chose:

> "First yearly charge only: the guarantee covers only the first yearly charge an account ever makes. Renewals are
> not refundable."

*This draft's reading (not Quinn's words).* The ruling changes one signed rule, P12 (cloud design `:1095-1098`).
Quinn confirmed P12 at signing on 2026-11-11 as "the money-back on every yearly charge, renewals included; … one
money-back per account in 12 months" (`:1149-1150`), and Amendment 2026-11-17 kept it (`:1316`, `:1361`). Two
places still state the old rule: the published terms (`site/terms.html:97`) and the catalog's sentence, which every
app build from v0.4.1 on and the subscribe confirmation show (`cloud/supabase/functions/_shared/price_catalog.ts:113`).
A v0.4.0 build shows no price line (A2, `docs/specs/2026-11-17-v0.4.0-new-ui-design.md:24-27`), and its checkout is
refused with "This version of Knowlu can't subscribe any more" (`billing-checkout/handler.ts:280-281`). The rest of P12
stays as it is:
- 30 days;
- the whole charge refunded;
- access ending on the day of the refund;
- the refunded charge not counting as a paid period;
- no money-back on the 4-week plan.

## 2. The three sentences that change, and what "first yearly charge" means

The proposals change only the words the ruling requires. Quinn was asked whether to take the proposed words in the
table below, and took each one on 2026-12-02:

Quinn, 2026-12-02: "Take these words (Recommended)"

| Where | As signed or published | Proposed (taken by Quinn, 2026-12-02) |
|---|---|---|
| P12, cloud design `:1095-1097` (its "Pell yearly is included." already went in 11-17, `:1273`) | "On request within 30 days of a yearly charge, the first or any renewal, the whole charge is refunded; this covers a forgotten renewal. Access ends the day of the refund. After a money-back refund, the account gets no second one for 12 months." | "On request within 30 days of the first yearly charge an account ever makes, the whole charge is refunded. Renewals, and any later yearly charge, are not refunded under it. Access ends the day of the refund." |
| Terms, *Refunds*, `site/terms.html:97`, sentence 2 | "Ask within 30 days of a yearly charge, the first one or any renewal, and we refund the whole charge." | "Ask within 30 days of the first yearly charge your account makes, and we refund the whole charge." |
| The same paragraph, sentence 7 | "An account gets one money-back refund in any 12 months." | "Renewals, and any yearly charge after your account's first, are not covered." |
| The catalog's words, `price_catalog.ts:113` | "30-day money-back guarantee on each yearly charge" | "30-day money-back guarantee on your account's first yearly charge" |

**Kept as they are.** P12's last two sentences, "The refunded charge is not a paid period (P8). The 4-week plan has no
money-back." (`:1098`). Every other sentence of the terms paragraph, its
bold heading "30-day money-back guarantee on the yearly plan." included, so the pin at `engine/tests/site.rs:935`
still holds, as does "Every condition is in this paragraph." The catalog line's form also stays: no stop, because the offer and the
confirmation add one (`price_catalog.ts:257`; `stripe-webhook/handler.ts:204`).

**Why these words.**
1. "an account ever makes" is Quinn's own phrase. The terms say "your account" because the page speaks to the reader (`site/terms.html:49`).
2. The exclusion is written out because the paragraph promises "Every condition is in this paragraph", and R4
   asks for every condition stated plainly under 16 CFR 239.3 (`docs/specs/2026-11-17-legal-pages-rewrite.md:118-120`,
   D8 `:241-247`).
3. The 12-month sentence goes because one money-back per account, ever, is stricter and leaves it nothing to do. "This covers a
   forgotten renewal" goes because renewals are now excluded.
4. The catalog line states the rule. It does not claim that this particular charge is covered, so it is true for every account. That
   matters because the offer reads no account (`billing-checkout/handler.ts:270`) and the confirmation adds the line for any
   yearly plan (`stripe-webhook/handler.ts:204`).

### P12a. The hard cases (each taken by Quinn on 2026-12-02, question 1; signed with P12)

These readings are worded to follow the ruling as plainly as possible.

- **(a) The trial.** *Taken.* **"A free trial charges nothing. The first yearly charge is the first charge after the trial."** The
  terms already call it "the first charge after your trial" (`site/terms.html:91`, `:98`).
- **(b) Money back, then yearly again.** *Taken.* **"An account that took the money-back and buys the yearly plan again gets no
  money-back: its first yearly charge was the one refunded."** *Why:* the refunded charge is a charge the account
  made, and this is the repeat that Quinn's first sentence rules out.
- **(c) Paid, lapsed, returns.** *Taken.* **"An account that paid a yearly charge, let the plan end and returns to yearly gets no
  money-back on the new charge."** *Why:* "ever makes" covers it.
- **(d) From the 4-week plan to yearly.** *Taken.* **"An account that has paid only 4-week charges gets the money-back on its
  first yearly charge."** *Why:* a 4-week charge is not a yearly charge. The only way to move is to cancel, let the period end and subscribe yearly,
  because switching is off (cloud design `:1519-1520`) and checkout refuses a second live subscription
  (`billing-checkout/handler.ts:311-317`).
- **(e) A duplicate.** *Taken.* **"A yearly charge Knowlu refunds because it charged the account twice is Knowlu's error and
  not a money-back. It does not use up the guarantee, and it does not count as the account's first yearly charge."** The
  guard refunds it as Knowlu's error (guard note `docs/specs/2026-12-01-second-subscription-guard-design.md:262-264`,
  its question 2). Without (e), a yearly duplicate refunded beside a kept 4-week plan (guard question 1) would use up
  the student's guarantee. No other refund changes which charge was first.
- **(f) A free first year.** *Taken.* **"A yearly charge of $0 under a promotion code is still the account's first yearly
  charge. The renewal after it is a renewal, and is not covered."** *Why:* the other reading would make a renewal
  refundable, against "Renewals are not refundable". A partial code leaves a charge, and the guarantee refunds what was paid.
- **(g) A new account.** *Taken.* **"An account deleted and made again is a new account."** *Why:* the ruling counts "an
  account", and the trial is counted the same way (`billing-checkout/handler.ts:311-318`). Closing this gap would need a new use of
  the deletion tombstone, which is kept only for abuse control (`cloud/supabase/migrations/20260910000300_deletion.sql:2`).

Each yearly charge an account makes is on its one Stripe customer, because the account keeps a single customer and
checkout reuses it (`20260910000100_accounts.sql:19`; `billing-checkout/handler.ts:337-350`). So (b) to (f) can be
checked from Stripe's records alone, as P15's cases are (cloud design `:1429-1431`).

## 3. Every other place that states or pins the guarantee

The search covered "money-back", "money back", `moneyBack`, "guarantee", "12 months", "each yearly charge", "any
renewal" and "refund" across the repository. Billing refunds are listed here. The judge and mail allowance "refunds" (`refund_call`,
`refund_allowance`) are call counters, not money, and are left out. Text held in Stripe, outside the repository, was not
searched: the product descriptions Checkout shows, and the Customer Portal's policy and terms fields. If either says "each
yearly charge", a student reads the old rule there. **Unverified (Stripe)** until T6's Dashboard read checks the live
and sandbox product descriptions and the Portal's policy fields for the guarantee.

**The site**
- `site/terms.html:97`: covered in §2.
- `site/index.html:447`, the FAQ, which is shown: "Pricing will be announced before launch. 30-day money-back guarantee on the yearly
  plan. Cancel anytime." The same line is at `:425`, in the pricing section, which has been `hidden` since 2026-11-18 (`:419-420`). This
  is Quinn's own line. Its words, "on the yearly plan" included, are Quinn's R4 quote (`docs/specs/2026-11-17-legal-pages-rewrite.md:118-120`;
  cloud design `:1358-1360`). A5' kept the guarantee on the homepage in a shorter form, "30-day money-back guarantee.
  Cancel anytime." (`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:36-37`, `:514`), and Amendment 2026-11-17 (8) kept
  the line (cloud design `:1451`). Taken by Quinn on 2026-12-02 (question 6): "30-day money-back guarantee on your first
  yearly charge. Cancel anytime."
- `site/terms.html:7`, `:17` (the descriptions say "refunds"), `site/privacy.html:127` (Link's "any refund it grants"):
  no change.

**The app's strings:** none. No file under `app/static` or the app's UI tests says "money-back" or "guarantee". The
Subscribe step, the upgrade sheet and the planned rejoin section show the server's offer lines as text, and none of those lines is
in the app (rejoin note `docs/specs/2026-12-01-rejoin-after-membership-ends-design.md:43-44`). Every build from v0.4.1
on shows the new words without an app release.

**Emails and notices**
- The subscribe confirmation adds the catalog's words for a yearly plan (`stripe-webhook/handler.ts:204`), so it
  changes with the catalog. The trial reminder (`:162-181`) and `billing-jobs`' mails (`billing-jobs/handler.ts:114`,
  `:133-136`) carry only the tax words.
- Stripe's page carries the terms link but no money-back words, so nothing on it changes. The session asks for the
  terms checkbox (`billing-checkout/handler.ts:219`), and the sandbox read records "a required checkbox agreeing to the
  seller's Terms of Service and Privacy Policy" (`docs/reports/2026-11-27-v041-s1-managed-payments.md:30`; v0.4.1
  pricing note `docs/specs/2026-11-19-v041-pricing-design.md:410-411`). `custom_text` is refused under Managed Payments
  (`handler.ts:220-224`), so the page does not state the money-back (pricing note `:412-414`). The catalog comment
  "Stripe's page adds the terms link" (`price_catalog.ts:45`) is therefore only partly stale: the link is there, the
  words are not. The test comment "The tax phrase and the money-back words, as the emails and Stripe's page use them"
  (`price_catalog_test.ts:178`) is stale.
- The guard's planned notice line, "This refund does not use your yearly money-back guarantee." (guard note `:369`), is
  true of what the refund does under (e), but it misleads one student: a returning yearly subscriber (P12a (c)), whose
  first yearly charge was long ago, reads it as a guarantee on the kept charge, writes in within 30 days and is refused.
  r1 proposed "This refund is not the money-back guarantee." Quinn chose the guard plan's words instead: "This refund
  is for our mistake. It is not a money-back refund." (guard plan
  `docs/plans/2026-12-02-second-subscription-guard-plan.md:188`, worktree `v042-guard-note`). They are true for every
  account too (§6).
- The one terms email (B2 Order step 5, B2 note `:1115-1121`; C1 D6) names this change too (§5).

**The cloud README.** In `cloud/supabase/README.md:194-195`, the "A refund by hand" bullet for the yearly money-back
gains one check before any money-back refund. Until the webhook learns of refunds (cloud design `:1433-1440`) this check
is the only thing that applies P12a, so it names each case. It reads Stripe's records for the account's one customer
(`20260910000100_accounts.sql:19`):
1. **Which yearly invoices count.** One that bills a year of the plan, whatever its amount: a subscription's first
   invoice when it had no trial, the first invoice after a trial, and each renewal. **The trial's own invoice never
   counts** (P12a (a)). Every first subscription is a trial (`billing-checkout/handler.ts:229, 318`), and the trial
   makes that first invoice zero (`billing-checkout/handler_test.ts:470-472`). Read literally, "the first paid yearly
   invoice" would find that invoice and refuse the real first charge. **An invoice that a promotion code took to
   nothing does count** (P12a (f)); otherwise the renewal after a free first year would be refunded. *Unverified
   (Stripe):* that the trial's invoice is the subscription's `billing_reason` `subscription_create` invoice, issued
   while it is trialing and marked paid. T6 reads one sandbox trial's invoices and confirms the fields before T2's words
   are final.
2. **Which charges are left out:** any yearly charge refunded as Knowlu's double charge (P12a (e)). It is either on a
   subscription the guard marked `knowlu_duplicate` (guard note `:230`) or refunded by hand with a note on the refund
   saying so. A hand refund under (e), or under P12b (question 5, taken), records that note on the refund in
   Stripe, as the refund reason "duplicate". This covers the duplicates the guard never marks: one on an account deleted
   before the guard ran (guard note `:505`, its §6 item 1) and one the student cancelled before the guard saw it (its
   §6 item 5, `:567-569`). *Unverified (Stripe):* that the Dashboard's refund form offers that reason under Managed
   Payments. T6 reads the form; if it does not, the note is a refund metadata key, named in T2.
3. **The charge asked about is covered** only if it is the earliest yearly invoice left after 1 and 2.

**No branch on the terms an account held** (question 4, as Quinn answered it). From the day the terms version that
carries this change is live (the tag's site deploy, §5 item 4), items 1 to 3 decide every money-back request, whatever
terms the account accepted. The check reads no `consents` row and no `accounts.tos_version`. r1's item 4, which read
the version held on the day of the charge and applied the old rule to an older one, is withdrawn, and with it the
re-review's N3. Before that day the published terms of 2026-11-21 decide, as they do now (§5 item 3).

The guard's T4 adds a line to the same bullet (guard note `:504`, `:583`).

**Tests and pins**
- `cloud/supabase/functions/_shared/price_catalog_test.ts:171` (the offer's yearly line) and `:180` (`WORDS.moneyBack`):
  the values move. The stale comment at `:178` is corrected with them (above).
- `cloud/supabase/functions/stripe-webhook/handler_test.ts:1073`, `:1100` (the confirmation's yearly line): the values move.
  `:1118-1125` and `:1146` read `WORDS` or invented words, so they stay.
- `engine/tests/site.rs:935` pins "30-day money-back guarantee on the yearly plan" in the terms. It still passes, because the heading stays.
  New pins: the two proposed sentences are present, and "the first one or any renewal" and "one money-back refund in any 12
  months" are absent. Question 6 is taken, so a homepage pin: the new line is in `site/index.html` and "money-back
  guarantee on the yearly plan" is not. Nothing pins the homepage's money-back words today (`:55-59` only lifts the
  "guarantee" ban), so without it a later site edit could restore the old words with no red test. Question 5 is
  taken, so a pin for its sentence. `:816` (the terms may say "guarantee") and `:55-59` (the homepage may) stay. No test pins
  "12 months" in its money-back sense. The terms' other "12 months" (`:98` case (d), `:129` liability) stay.
- `app/tests/ui_plans.rs:19-34` reads only the catalog's `SELLING` and `PlanKey`: unchanged.

**Signed and design documents** (this draft edits none of them)
- Cloud design P12 (`:1095-1098`), the signing record (`:1149-1151`) and Amendment 2026-11-17's "What still stands"
  (`:1316`) are named in §8's "What it replaces". The body is not rewritten, just as 11-17 named P12's Pell sentence and left the body alone
  (`:1273`). 11-17's (3), "The money-back is 11-10's (8) on P12's terms" (`:1361`), stands on P12 as amended.
- The rest of the cloud design is not edited either:
  - 11-10's ruling (8) itself, "The yearly plan carries a 30-day money-back guarantee … Its terms are P12"
    (`:1045-1046`), stands on P12 as amended.
  - 11-17's (3) with R4's quote (`:1357-1360`) also stands. Its "on the yearly plan" stays true, because the guarantee is
    still on the yearly plan only.
  - P4's "P12's money-back still applies to that renewal" (`:1068`) already went, whole, in 11-17 (`:1263`).
  - These are records, read against P12 as amended: the margin check's refund cost (`:1142`); the lawyer's read of "P12's
    money-back terms" (`:1180`); the consequences' refund path and webhook (`:1191`, `:1195`); and the site's
    money-back line (`:1211`).
  - Also records: (4)'s `academic_year` reading (`:1363`), moot by `:1364-1365`, and the interim terms that never
    published (`:1393`).
- `VISION.md:154-155`, "with a 30-day money-back guarantee on each yearly charge", is in Quinn's words. Taken by Quinn
  on 2026-12-02 (question 7): "with a 30-day money-back guarantee on an account's first yearly charge". The main
  session makes the edit, only after Quinn signs. The amendment marker after the line (`VISION.md:156-157`, "*(amended
  2026-11-27, the cloud design's Amendments 2026-11-10 and 2026-11-17, signed by Quinn)*") adds the cloud design's
  Amendment 2026-12-02 in the form it already uses (T5; re-review N5).
- The legal note (`docs/specs/2026-11-17-legal-pages-rewrite.md`) is superseded where it states the old rule, and is not edited:
  - its approved §4 terms text (`:651`), which carries both sentences this change removes word for word ("the first one
    or any renewal", "An account gets one money-back refund in any 12 months"), and from which the published paragraph came;
  - D8 (`:241-247`: "within 30 days of any yearly charge … one per account in 12 months");
  - its interim wording (`:745-748`), which was never published.
  Its other mentions stand as written:
  - U10's `academic_year` reading (`:178`, moot);
  - I5's disclaimer, which cannot swallow the money-back (`:282`);
  - the old homepage's yearly promise (`:724`);
  - the release row that links the site's money-back line to *Refunds* (`:791`);
  - C7, the subscribe step stating "on yearly, the money-back terms" (`:837`), which now means P12 as amended, as P9 does;
  - bump B's pin list holding "30-day money-back guarantee on the yearly plan" (`:897`), still true because the heading stays;
  - lawyer item 12, the disclaimer beside the guarantee (`:957`);
  - gap 3's row (`:1056`), every condition in one paragraph, which the new paragraph keeps.
- The v0.4.1 pricing note quotes the old line as what the server sends and as D8's Stripe sentence
  (`docs/specs/2026-11-19-v041-pricing-design.md:74-75`, `:397-398`). It also mentions the guarantee at `:20`, `:25`,
  `:89`, `:305` (the confirmation's sentence), `:402`, `:412-414` (the money-back is on the app's Subscribe step, not on
  Stripe's page), `:568`, `:585` and `:825`. It is that lane's record and is not edited. The same holds for:
  - its plan (`docs/plans/2026-11-19-v041-pricing-plan.md:350, :401, :821, :1259`, the money-back words from the catalog);
  - the v0.4.0 plan (`docs/plans/2026-11-17-v0.4.0-new-ui-plan.md:308, :318, :801, :837`, the homepage's line and the
    dropped "guarantee" ban);
  - the v0.4.0 design's other mentions (`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:24`, `:99`, `:514`, `:526`).
- `HANDOFF.md:75` ("a 30-day money-back on the yearly plan") and `:98` ("the yearly guarantee"): `docs-keeper` updates them after signing.
- The lawyer's list. LW-3 "the money-back promise" (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:2035`) and the
  legal note's item 3 (`:937`) take:
  - the new paragraph and P12a;
  - that the change is material but is not one that "costs you money" under `site/terms.html:137` (question 3, taken);
  - whether a yearly charge made while the 2026-11-21 terms applied can be refused a refund those terms promised,
    given C1 D6 reads "applies to you" as the moment an account accepts (C1 `:193-195`; question 4).
- The guard, rejoin, B2 and C1 notes are covered in §6. The reports under `docs/reports/` are records and are never edited.

## 4. Unchanged, and said so

- **The 4-week plan** still has no money-back, and its four refund cases stand word for word: (a) a charge after cancelling or deleting,
  (b) a double charge, (c) no trial reminder, (d) a forgotten cancel within 7 days, once in 12 months (`site/terms.html:98`; P15, cloud design
  `:1419-1431`).
- **The under-18 refund** of everything paid (`site/terms.html:100`).
- **Refunds the law requires**, the refund when Knowlu ends an account or closes down (`:99`, `:124`, `:125`), and the refund
  of the rest of the period when a terms change costs money (`:137`).
- **Link's own policy**: "Link may also refund a charge under its own policy, and nothing here limits that" (`:99`; `:80`).
- **What a refund does**: access ends that day (`:85`, `:97`), and the refunded charge is not a paid period (P8, as 11-17 words it,
  `:1267-1268`). Refunds are still made by hand, and the subscription is cancelled at once (cloud design `:1433-1440`; README
  `:191-195`).
- **P9** (`:1083-1087`): the app's step still states "on yearly the money-back terms of P12", which now means P12 as amended, and the
  new catalog line states it.
- **The open item on cancelling a yearly plan** (`:1172-1174`): "inside P12's 30 days" now means the 30 days after the
  account's first yearly charge.
- **Prices, the trial, the notice windows, the liability cap's 12 months** (`site/terms.html:78-81`, `:91-93`, `:129`).
  `CLAUDE.md`'s Direction line does not mention the money-back, so nothing in `CLAUDE.md` changes.
- **The guard's refund of a yearly duplicate** and the answer its question 2 recommends on the refund and the
  guarantee. Only that question's premise, its terms-line part and the notice line's words move (§6; question 5).

## 5. How the change reaches people

1. **It is a terms change, and a material one** (question 3, taken). It narrows a written refund promise. For a material change the terms promise
   an email "at least 14 days before the change applies to you" and an ask to accept the new version before you go on.
   A smaller change gets only a new date (`site/terms.html:137`).
2. **Who it reaches today.** Production holds two accounts, both Quinn's (`HANDOFF.md:173-174`, read 2026-11-30).
   Quinn's own statement is "we have zero customers right now" (2026-11-20, cloud design `:1369-1373`), and the guard note
   reads production's only subscribers as Quinn's test accounts (`:921-923`). **Unverified:** whether any yearly charge has
   ever been made on production. The repository records one live charge at $0 and does not name its plan ("the only live
   charge so far was at $0", cloud design `:1159-1160`, as of 2026-11-11). The pre-tag proof used "a promotion code
   Quinn supplied", started a trial and cancelled it (`HANDOFF.md:115-119`). Under P12a (f) a $0 yearly charge under a
   promotion code is a first yearly charge, so T6 counts yearly invoices of any amount, and keeps the trial's invoice
   apart from one a promotion code took to nothing, as §3's check does. T6's count settles it. So the email goes to
   Quinn, and nobody loses a refund they hold now.
3. **The release: B2's one terms version, in v0.4.2** (question 2, taken). B2 puts its terms changes into one version because
   "Putting all of it in one version spends one terms change, not three" (B2 note,
   `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:626-627`). This change can join only before B2's terms text is final.
   The notice email goes "once T3's terms text is final" (B2 `:1115-1121`), and C1 says "The terms text is final when it
   goes out" (C1 D6, `:196-198`). Quinn answered B2's questions on 2026-12-02 and took every recommendation but
   question 7, Knowlu's own mail host, which is "Not decided yet" (the session's record; not yet in the note). B2's T3
   starts only after questions 1, 6 and 7 are answered (B2 `:1099`), so it cannot start yet, and this change can still
   join it. If this change misses B2, it takes the next terms version, with its own email and ask.
   Until then the published terms remain the promise, honoured by hand.
4. **The order.**
   - The change goes inside B2's PR: the catalog words go in B2's T2, which already edits `price_catalog.ts:94` (B2 `:1098`); the page goes in B2's T3;
     the pins go in B2's T1. The catalog words and their test values belong to B2's terms half, not to the rest of T2 (item 5; §6).
   - One email covers this change and B2's (B2 question 14, `:1332-1335`).
   - C1 comes second, in the same tag (B2 question 10, taken), with a fourth and a fifth line in its first key (§6).
   - Deploys follow B2's order: the tag publishes the page first, and then the three billing functions go out with the new words (B2
     `:562-568`). No billing function goes to production from `main` between B2's merge and the tag (B2 `:575-577`), so the offer never states
     the new rule before the page does. The app needs no change, though v0.4.2 is an app tag anyway.
5. **If B2's terms half comes out.** C1 rides the tag and Quinn accepts B2's terms in the app (B2 question 10; C1
   question 2; both taken), so B2's count gate on the terms half is replaced by C1 D6's notice count (C1 D9 "Same tag", `:314-316`).
   The terms half then comes out under count (a) or (b) (B2 `:594-602`) only if C1 slips from the tag. If it does,
   the catalog line comes out with the page.
   `price_catalog.ts:113`, `price_catalog_test.ts:171, 180` and `stripe-webhook/handler_test.ts:1073, 1100` belong to
   B2's terms half (§6): under count (a) they stay as they are, and under count (b) T7's revert puts them back. Otherwise
   the Subscribe step and every yearly confirmation would state a narrower guarantee than the binding terms, with no
   email and no ask. C1 then carries B2's terms sentences (C1 D9, `:320-327`; C1 question 5, taken), and this change goes with them under
   C1's rules, the catalog line and its test values included. The catalog line moves only with the page.
6. **Charges made before the change applies** (question 4, as Quinn answered it). From the day the terms version that
   carries this change is live, the new rule decides every money-back request, whatever terms the account accepted.
   §3's hand check therefore does not branch on the terms an account held. r1 read each charge under the terms the
   account held on the day of that charge; Quinn chose the new rule for everyone at once instead. The case is empty
   today: production holds two accounts, both Quinn's (`HANDOFF.md:173-174`), and B2's counts (a) and (b) still gate
   the tag (B2 `:594-602`; with C1 in the tag, count (b) is C1 D6's notice count, C1 `:202-204`). Whether a yearly
   charge made while the 2026-11-21 terms applied can be refused a refund those terms promised is on the lawyer's
   list (§3).

## 6. What the four notes must change (for their authors; not edited here)

Each change is made by that note's own planner (Opus 5.5, xhigh) once Quinn signs. Each re-review goes to `reviewer` (Opus 5.5, high).

- **The second-subscription guard** (`docs/specs/2026-12-01-second-subscription-guard-design.md`):
  - G6's reason (`:262-264`) rests on "the only yearly refund the terms name is the money-back (`:97`)", and question 2
    (`:911-917`) adds "one in any 12 months" (`:913-914`). After signing, the terms name a first-charge guarantee. P12a (e) settles the part of question 2
    about not using the guarantee, and it adds one point: the duplicate also does not count as the first yearly charge.
  - Question 2's terms-line part ("if you want a terms line, it goes into the terms change after B2's", `:915`) asks for
    the duplicate line that this draft's question 5 includes; question 5 also adds a yearly charge after cancelling or
    deleting (re-review N2). Quinn took question 5 on 2026-12-02, so the guard note withdraws its terms-line part. The
    guard's author records that; this draft only names it.
  - §6 items 1, 2 and 5 refund a yearly duplicate "as question 2 rules" (`:555`, `:558`, `:568-569`). They follow
    that one answer, and each of those hand refunds records the note that §3's README check reads.
  - §6 item 7, "The yearly money-back on the kept subscription, as before." (`:571`), gains "if its charge is the
    account's first yearly charge (P12 as amended)".
  - The §4 row (`:504`) adds: "and its charge is not the account's first yearly charge (P12a (e))".
  - §7's README row (`:583`) gives the money-back bullet the `knowlu_duplicate` sentence. §3's check here reads the same
    mark (its item 2), in the same bullet. Whichever of the guard's T4 and this change's T2 merges second rebases on the
    other, finding the bullet by heading.
  - The notice's bracketed line (`:369`, `:387`) is reworded to "This refund is for our mistake. It is not a money-back
    refund." The current line implies a guarantee that a returning yearly subscriber (P12a (c)) no longer holds (§3).
    r1 proposed "This refund is not the money-back guarantee."; Quinn chose the guard plan's line instead (guard plan
    `:188`, worktree `v042-guard-note`).
    Quinn, 2026-12-02: "This refund is for our mistake. It is not a money-back refund."
- **The rejoin lane** (`docs/specs/2026-12-01-rejoin-after-membership-ends-design.md`):
  - Question 3 (`:602-611`) is answered by the ruling, and the other way. There is no second money-back and no standing exception to P12.
    The question is withdrawn, together with its "offer that reads the account".
  - The new catalog line is true for every account, so the plans screen promises nothing the terms withhold.
  - §1's illustration (`:39`) takes the new words.
  - The row "The money-back refund taken" (`:144`) drops "A second money-back within 12 months is question 3" and gains "no
    second money-back (P12 as amended)".
- **B2** (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md`). Question 2 is taken. Quinn answered B2's questions
  on 2026-12-02, taking every recommendation but question 7 ("Not decided yet"), so C1 rides v0.4.2's tag (B2
  question 10; §5 items 3 and 5):
  - D12's table (`:531-541`) gains the two `:97` rows from §2, the P12b row after `:98` (question 5, taken; re-review
    N4), and the homepage rows (question 6, taken).
  - `price_catalog.ts:113`, `price_catalog_test.ts:171, 180` and `stripe-webhook/handler_test.ts:1073, 1100` belong to
    B2's terms half. They join count (a)'s "stay as they are" list (`:594-597`) and T7's revert file list (`:598-602`,
    `:1103`), so the catalog line never states a rule the published page does not (§5 item 5). With C1 in the tag,
    those lists are used only if C1 slips from it.
  - T2's files (`:1098`) gain `price_catalog.ts:113` and the two test files above.
  - T2's README scope ("in its Google connection and Forwarded mail sections only", `:1098`) gains the Billing
    section's "A refund by hand" bullet (`cloud/supabase/README.md:191-195`, §3's check). Its "no other v0.4.2 lane
    edits the file" names this change, under the same rebase-by-heading rule as the guard's T4.
  - T1 (`:1097`) gains §3's site pins.
  - T3 (`:1099`) gains `site/terms.html:97` and question 5's sentence after `:98`, and `site/index.html:425`, `:447`.
  - The list of tests whose values move (`:948`) gains `price_catalog_test.ts:171, 180` and `handler_test.ts:1073, 1100`.
  - Order step 5's email (`:1115-1121`) names this change.
- **C1** (`docs/specs/2026-12-01-v042-terms-reacceptance-design.md`, worktree `v042-c1-spec`). Quinn took all seven of
  C1's recommendations on 2026-12-02 (the session's record; not yet in the note), and C1 rides v0.4.2's tag (B2
  question 10):
  - D2's first key (`:119-125`) gains a fourth line (**Quinn words this**): "The 30-day money-back guarantee now covers
    only your account's first yearly charge; renewals are not covered."
  - Question 5 is taken, so the key also gains a fifth line, because it lists every terms change in the version
    (**Quinn words this**; re-review N4): "The terms now promise a full refund of a yearly charge made after you
    cancelled or deleted your account, or made twice for the same period, if you write within 30 days."
  - D2's "Its three lines are [NEW]" (`:119`) and D9's "and the three lines stand" (`:324`) become five. Question 4's
    "the three terms lines" (`:503`) is answered, so it stays as the record of what Quinn took; the fourth and fifth
    lines are this draft's, and each is still **Quinn words this**. A7 (`:254-255`) does not change: it pins line 1, the panel's live-region sentence
    (`:98`, `:103`), and the hold and leave lines, not the key's lines.
  - D9's carried files (`:320-327`: `site/terms.html`, `price_catalog.ts:94`, the terms pins) gain `price_catalog.ts:113`,
    `price_catalog_test.ts:171, 180` and `stripe-webhook/handler_test.ts:1073, 1100`, so the catalog line moves only
    with the page (§5 item 5). C1 carries B2's terms half if B2's count takes it out (C1 question 5, taken).
  - Question 1 (`:482-486`) is answered: B2's terms are material. This change is material in its own right (question
    3, taken), so the question gains nothing.
  - D2's "A later change that costs money" line (`:125`) is not used for this change (question 3, taken).

## 7. Tasks

The files are disjoint across T1, T2, T3, T5 and T5b. Question 2 is taken, so T1 to T3 run inside B2's T1 to T3 and its plan's
fidelity ledger. Only if this change misses B2's version (§5 item 3) does it get its own short plan with a ledger, and T4 runs.

| Task | Builds (model, effort) | Files | Reviews | Why this agent; waits for |
|---|---|---|---|---|
| T0 | Quinn | none | none | Answers the questions below and signs. **[Quinn's word]** |
| R0 | `reviewer` (Opus 5.5, high) | this draft | none | One review and one re-review, filed in `docs/reports/`, before T0 |
| T1 | `test-writer` (Opus 5.5, high) | `engine/tests/site.rs` | `reviewer` (Opus 5.5, high) | The pins come first and fail against today's page (§3): the terms pins, the homepage pin (question 6, taken), and the pin for question 5's sentence (taken). They pin text Quinn signs, so they follow T0 |
| T2 | `cloud-engineer` (Opus 5.5, high) | `price_catalog.ts:113` (and the comment at `:45`, partly stale: Stripe's page still adds the terms link but shows no money-back words), `price_catalog_test.ts:171, 180` (and the stale comment at `:178`), `stripe-webhook/handler_test.ts:1073, 1100`, `cloud/supabase/README.md:194-195` (§3's check: its three items, and the line that applies them to every account, question 4) | `contract-reviewer` (Opus 5.5, xhigh) and `reviewer` | `cloud/` is its area, and its tests come first inside the task. These are the words a student reads about money before the card. The catalog line and its test values are B2's terms half (§5 item 5). The README bullet is shared with the guard's T4, and whichever merges second rebases on it, finding its lines by heading. Follows T0, and T6's sandbox read for the fields §3's check names |
| T3 | `console-ui` (Opus 5.5, high) | `site/terms.html:97` (and question 5's sentence after `:98`), `site/index.html:425, 447` (question 6) | `reviewer` | `site/` is its area. It changes published terms. **[Quinn's word]** |
| T4, only if this change misses B2's version | `contract-engineer` (Opus 5.5, xhigh) | `app/src/account.rs:24`, with T2 and T3 moving `price_catalog.ts:94` and `site/terms.html:48, 139` to the same date | `contract-reviewer` (Opus 5.5, xhigh) | `TOS_VERSION` is on the contract list, and the three values are tied by `ui_wizard.rs:307-316` and `price_catalog_test.ts:377-385` |
| T5 | main session | cloud design (the signed block, appended exactly as signed at the end of the file, after Amendment 2026-11-17's last line, `:1554`), `VISION.md:154-157` (Quinn's exact words, taken in question 7, and the amendment marker at `:156-157`, which adds the cloud design's Amendment 2026-12-02 in the form it already uses; re-review N5), only after Quinn signs | `reviewer` | Signed text and Quinn's words, which a pass that normalises a quote would change. Earlier amendments were added by the controller (cloud design `:437`). **[Quinn's word]** |
| T5b | `docs-keeper` (Sonnet 5.5, high) | `HANDOFF.md:75, 98` | `reviewer` | Documents only, after signing |
| T6 | main session | none | none | The production count: accounts that are not Quinn's, plus yearly invoices of any amount, with the trial's invoice kept apart from one a promotion code took to nothing (§5 item 2), read-only, with Quinn reading Stripe's live Dashboard. **[Quinn's word]** In the same Dashboard read, live and sandbox: Checkout's product descriptions and the Customer Portal's policy and terms fields, for any statement of the guarantee (§3); one sandbox trial's invoices, for the fields §3's check names; whether the refund form offers the reason "duplicate" (§3). The one email. **[Quinn's word]** Staging deploy and the live proof: on a scratch profile and scratch vault, driven through the DOM, the Subscribe step and a sandbox yearly checkout's confirmation show the new line. The production deploy after the tag's site deploy, and any refund. **[Quinn's word]** |
| Merge | `integrator` (Opus 5.5, high) | B2's squash merge, or this change's own | none | The merge train |
| Notes | each note's planner (Opus 5.5, xhigh) | the four notes, per §6 | `reviewer` | Their authors' edits |

**What must not break**, held by tests:
- the terms tie: figures, version and notice bounds (`price_catalog_test.ts:283-375`);
- the version tie (`:377-385`; `ui_wizard.rs:307-316`);
- the confirmation still takes its words from the catalog (`handler_test.ts:1115-1135`);
- the app's plan scripts hold no price literal, so the offer stays the server's (`ui_wizard.rs:616-629`).

## 8. The signature block (signed 2026-12-02)

> ## Amendment 2026-12-02 — the money-back guarantee: the first yearly charge an account ever makes, renewals not refundable (Quinn's ruling of 2026-12-02) — **SIGNED by Quinn, 2026-12-02**
>
> Authority: Quinn's ruling of 2026-12-02, quoted in §1 of the draft
> (`docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`), and Quinn's answers of 2026-12-02 to the
> draft's questions, recorded under each there. Reviewed twice (`docs/reports/2026-12-02-money-back-draft-review.md`,
> `docs/reports/2026-12-02-money-back-draft-rereview.md`).
> Signed by Quinn on 2026-12-02 ("I sign the money-back amendment as worded").
>
> **What it replaces.**
> - P12's "a yearly charge, the first or any renewal", its "; this covers a forgotten renewal" and its "After a money-back
>   refund, the account gets no second one for 12 months." (`:1095-1097`).
> - The signing record's "the money-back on every yearly charge, renewals included" and "one money-back per account in
>   12 months" (`:1149-1150`).
> - Amendment 2026-11-17's "What still stands" line "the 30-day money-back on each yearly charge" (`:1316`), which now
>   reads "on an account's first yearly charge".
>
> > **The money-back (Quinn's ruling of 2026-12-02).** "I don't think they should be able to get their money back once
> > every 12 months. Just the 30-day guarantee"; then, of three choices: "First yearly charge only: the guarantee covers
> > only the first yearly charge an account ever makes. Renewals are not refundable."
>
> **P12, as amended** (8). "On request within 30 days of the first yearly charge an account ever makes, the whole
> charge is refunded. Renewals, and any later yearly charge, are not refunded under it. Access ends the day of the
> refund. The refunded charge is not a paid period (P8). The 4-week plan has no money-back."
>
> **P12a. What the first yearly charge is** (the draft's question 1; Quinn, 2026-12-02: "Sign all seven (Recommended)").
> - (a) "A free trial charges nothing. The first yearly charge is the first charge after the trial."
> - (b) "An account that took the money-back and buys the yearly plan again gets no money-back: its first yearly
>   charge was the one refunded."
> - (c) "An account that paid a yearly charge, let the plan end and returns to yearly gets no money-back on the new
>   charge."
> - (d) "An account that has paid only 4-week charges gets the money-back on its first yearly charge."
> - (e) "A yearly charge Knowlu refunds because it charged the account twice is Knowlu's error and not a money-back.
>   It does not use up the guarantee, and it does not count as the account's first yearly charge."
> - (f) "A yearly charge of $0 under a promotion code is still the account's first yearly charge. The renewal after
>   it is a renewal, and is not covered."
> - (g) "An account deleted and made again is a new account."
>
> **P12b. A yearly charge made in error.** A separate ruling that this amendment records, and not a reading of the
> ruling of 2026-12-02, which only narrowed the guarantee. Quinn took it in the draft's question 5 (Quinn, 2026-12-02:
> "Yes, add the sentence (Recommended)"): "We also refund in full a yearly charge that came after you had cancelled or
> deleted your account, or that charged you twice for the same period, if you write within 30 days of it. That refund
> is not the money-back guarantee, and the charge does not count as your first yearly charge."
>
> **When it applies** (the draft's question 4; Quinn, 2026-12-02: "New rule for everyone at once"). From the day the
> terms version that carries this amendment is live, P12 as amended and P12a decide every money-back request, whatever
> terms the account accepted.
>
> **Consequences (not done by this amendment).** The terms' Refunds paragraph (`site/terms.html:97`, its sentences 2
> and 7 as the draft's §2 words them, and P12b's sentence after `:98`) and the catalog's words, "30-day money-back
> guarantee on your account's first yearly charge", in the terms version that carries them, with the email and the
> ask the terms promise for a material change. The homepage's line, "30-day money-back guarantee on your first yearly
> charge. Cancel anytime." The hand refund's check in the cloud README. VISION's One edition line, "with a 30-day
> money-back guarantee on an account's first yearly charge", with its amendment marker citing this amendment. The
> guard, rejoin, B2 and C1 notes, by their authors.
>
> **Not done by this amendment.** No code, page, VISION or CLAUDE.md line changes here. The 4-week cases (a) to (d), the
> under-18 refund, refunds the law requires and Link's own policy are untouched.

"**UNSIGNED**" becomes "**SIGNED by Quinn, <date>**" only on Quinn's own word, quoted the way the cloud design quotes it at `:439`
and `:1253-1254`. Signing changes only that word and the date line, "Signed by Quinn on ____ ("____")."; the rest of
the block is the wording Quinn took on 2026-12-02. The block then joins the cloud design at the end of the file, after Amendment 2026-11-17's last line
(`:1234-1554`), appended by the main session exactly as signed (T5).

## Questions that are Quinn's

Your ruling (first yearly charge only, renewals not refundable) is not asked again. Each question below has one recommendation.
Quinn's answer of 2026-12-02 is recorded under each.

1. **Do you sign the readings in P12a, (a) to (g), as worded (§2)?** *Recommendation:* yes. *Reason:* each one follows
   "the first yearly charge an account ever makes" and "Renewals are not refundable" word for word. The one exception is (e), which
   stops Knowlu's own double charge from using up a student's guarantee.
   Quinn, 2026-12-02: "Sign all seven (Recommended)"
2. **Does this ride B2's one terms version in v0.4.2?** *Recommendation:* yes, if you sign before B2's terms text is final
   (§5 item 3). *Reason:* that is one version, one email and one ask instead of two (B2 D12), and B2's T2 already edits the
   catalog file. If you sign later, the change waits for the next terms version, and the published terms are honoured until then.
   Quinn, 2026-12-02: "Yes, with B2 in v0.4.2 (Recommended)"
3. **Is it a material change, and does it "cost you money" under `site/terms.html:137`?** *Recommendation:* material,
   with a fourth line in C1's ask (§6), but not a change that costs money, so no extra refund-the-rest line. *Reason:* it
   narrows a written refund promise, which is what the notice rule is for, but it charges nobody more and takes back nothing
   anyone has paid. It goes on the lawyer's list beside LW-3.
   Quinn, 2026-12-02: "Material, not "costs money" (Recommended)"
4. **What if a count finds a yearly subscriber who is not yours?** *Recommendation (r1, not taken; kept as history):* each charge keeps the guarantee of
   the terms that account held on the day of the charge, honoured by hand (§3's README check). You decide before the tag, as B2's
   question 12 has you do for an outside account on older terms (B2 `:1320-1325`). *Reason:* C1 reads "applies to you" as the moment of acceptance (C1 D6), and with no outside
   customers this costs nothing today.
   Offered: "Yes, old terms honoured by hand (Recommended)" and "New rule for everyone at once: the new rule applies
   from the tag whatever terms the account accepted".
   Quinn, 2026-12-02: "New rule for everyone at once"
   *What the draft now does.* From the day the terms version that carries this change is live, the new rule decides
   every money-back request, whatever terms the account accepted. §3's README check no longer branches on which terms
   an account held, and §5 item 6 says so. The case is empty today: production holds two accounts, both Quinn's
   (`HANDOFF.md:173-174`), and B2's counts (a) and (b) still gate the tag (B2 `:594-602`; with C1 in the tag, count
   (b) is C1 D6's notice count, C1 `:202-204`). The lawyer's list gains whether a yearly charge made while the
   2026-11-21 terms applied can be refused a refund those terms promised, given C1 D6 reads "applies to you" as the
   moment an account accepts (§3). §8's block records the rule under "When it applies".
5. **Yearly charges Knowlu should never have made (a separate ruling, P12b; not a reading of 2026-12-02's).** P12 as
   signed also covered a yearly charge made after the student cancelled or deleted, and a double yearly charge. The
   ruling ends that cover, and the terms' cases (a) to (d) are for 4-week charges only (`site/terms.html:98`). This does
   not reopen "Renewals are not refundable": it is only about charges made in error. It would add a refund promise that
   the ruling did not make, so if you take it, the amendment records it as your own ruling (§8, P12b). Proposed, after
   `:98` (taken as worded, 2026-12-02): "We also refund in full a yearly charge that came after you had cancelled or deleted
   your account, or that charged you twice for the same period, if you write within 30 days of it. That refund is not
   the money-back guarantee, and the charge does not count as your first yearly charge."
   **This includes the terms line the guard's question 2 asks for, and adds a yearly charge after cancelling or
   deleting** (guard note `:911-917`). The guard's question recommends its line "goes into the terms change after
   B2's". Answer it once, here: either this question replaces the guard's terms-line part, and the guard note
   withdraws it, or you decline it. If you decline it, the guard's question keeps the duplicate line, and a yearly
   charge after cancelling or deleting has no terms line.
   *Recommendation:* yes, here, and the guard note withdraws its terms-line part. *Reason:* both are Knowlu's errors,
   and the guard already refunds the second one. The ruling is what removes the double-yearly cover, so the sentence that
   puts it back goes in the same terms version that narrows the guarantee. One answer then gives one sentence and one
   release. The guard's "B2's text is frozen too early" (guard note `:916-917`) applies only once B2's T3 text is
   final, the same condition question 2 sets for this whole change (§5 item 3): before that point the line can join
   B2, and after it P12b and this change move to the next version together. If this change misses B2 (question 2), P12b goes with it to the next version. A renewal sent without its
   renewal notice is left to the lawyer (LW-2). That notice is owed by 2027-06-30, before any yearly renewal can fall due
   (`HANDOFF.md:150-155`).
   Quinn, 2026-12-02: "Yes, add the sentence (Recommended)"
6. **The homepage's line, "30-day money-back guarantee on the yearly plan. Cancel anytime."** (`site/index.html:447`,
   and the hidden `:425`). *Recommendation:* "30-day money-back guarantee on your first yearly charge. Cancel anytime.", in
   the same tag. *Reason:* the line advertises the guarantee, so its limit should go with it (R4: "state every condition
   plainly"). It is your line: its words, "on the yearly plan" included, are your R4 quote (legal note `:118-120`),
   so the new words are yours.
   Quinn, 2026-12-02: "Yes, that line (Recommended)"
7. **VISION's One edition line** (`VISION.md:154-155`). *Recommendation:* "with a 30-day money-back guarantee on an
   account's first yearly charge". *Reason:* VISION states P12 today, and should not contradict the latest signed ruling.
   Quinn, 2026-12-02: "Yes, update VISION (Recommended)"

## What round 1 changed

Review: `docs/reports/2026-12-02-money-back-draft-review.md` (FAIL), plus the fact-check. One line per finding.

**The review**
- **I1** (the hand check cannot find the first charge): applied. §3's README check now has four items: which yearly invoices count (the trial's invoice never, a promotion code's $0 invoice always), duplicates left out by the guard's mark or a hand-refund note, the earliest left, and the version read from `consents`. The Stripe field values are *unverified (Stripe)* and are read in T6. T2's scope says "all four items".
- **I2** (B2's pull-out and revert leave the new catalog words): applied. §5 item 5 and §6's B2 and C1 bullets put `price_catalog.ts:113` and its test values in B2's terms half, count (a)'s list, T7's revert and C1 D9's carried files. The catalog line moves only with the page.
- **M1** (B2's T2 scopes the README out of Billing): applied. §6's B2 bullet widens T2's README scope and names this change in B2's "no other lane" sentence.
- **M2** (`:1555` does not exist): applied. T5 and the paragraph after §8 cite `:1234-1554` and "after Amendment 2026-11-17's last line".
- **M3** (a live $0 charge is on record): applied. §5 item 2 names it (cloud design `:1159-1160`) and the pre-tag proof's promotion code. T6 counts yearly invoices of any amount, with the trial's kept apart.
- **M4** (question 5 adds a promise and repeats guard question 2): applied. Question 5 marks P12b as a separate ruling and asks Quinn once, replacing the guard's terms-line part or withdrawn. §6's guard bullet, §8's P12b line and §4 follow.
- **M5** (the guard's notice line misleads under (c)): applied. §3 and §6 have the guard's planner reword it to "This refund is not the money-back guarantee." (**Quinn words this**).
- **M6** (three missed places): applied. T1 gains the homepage pin (question 6) and question 5's pin. §3 marks Stripe-held text *unverified (Stripe)*, and T6 reads it.
- **M7** (`docs-keeper` given the signed block): applied. T5 is the main session's (the cloud design block, exactly as signed, and VISION). The new T5b gives `docs-keeper` only `HANDOFF.md:75, 98`.

**The fact-check, wrong**
- **Stripe's page and `:45`**: applied. §3 says Stripe's page carries the terms link (`handler.ts:219`; S1 report `:30`; pricing note `:410-411`) but not the money-back words. `price_catalog.ts:45` is partly stale, and `price_catalog_test.ts:178` is named as stale. T2 lists both.
- **C1's "three lines"**: applied. §6 names D2 `:119`, D9 `:324` and question 4 `:503` as the counts that become four, and says A7 (`:254-255`) does not change.
- **The homepage line's source**: applied. §3 and question 6 cite R4's quote (legal note `:118-120`; cloud design `:1358-1360`) for "on the yearly plan". A5' (`:36-37`, `:514`) is cited for the shorter form.
- **Guard quote**: applied. §6 quotes G6's reason (`:262-264`) without the 12-month clause and puts "one in any 12 months" at question 2 (`:913-914`) only.
- **§1, "every app build"**: applied. Now "every app build from v0.4.1 on". A v0.4.0 build shows no price line and is refused (v0.4.0 design `:24-27`; `handler.ts:280-281`).

**The fact-check, missing** (each added to §3's "Signed and design documents" unless named)
- Legal note `:651`, the approved terms text the page came from: added as superseded, not edited.
- Legal note `:178`, `:282`, `:724`, `:791`, `:837`, `:897`, `:957`, `:1056`: added, each with why it stands.
- Cloud design `:1045-1046`, 11-10's ruling (8): added. It stands on P12 as amended.
- Cloud design `:1068`: added, as P4's sentence, not P5's. `:1066` opens P4, and 11-17 superseded P4 and P5 whole (`:1263`).
- Cloud design `:1142`, `:1180`, `:1191`, `:1211`, `:1357-1360`, `:1363`, `:1393`: added, with `:1195` beside `:1191`.
- v0.4.1 pricing note `:20`, `:25`, `:89`, `:305`, `:402`, `:412-414`, `:568`, `:585`, `:825`: added as that lane's record.
- v0.4.1 pricing plan `:350`, `:401`, `:821`, `:1259`: added as a lane record.
- v0.4.0 plan `:308`, `:318`, `:801`, `:837`: added as a lane record.
- v0.4.0 design `:24`, `:99`, `:514`, `:526`: added as a lane record.
- Guard note `:568-569`, `:571`, `:583`: added to §6's guard bullet. `:555` and `:558` are added beside `:568-569` because they carry the same "as question 2 rules".

## What round 2 changed

Re-review: `docs/reports/2026-12-02-money-back-draft-rereview.md` (PASS), and Quinn's answers of 2026-12-02. Asked
whether to apply the re-review's five findings as its "For Quinn" list recommends:

Quinn, 2026-12-02: "Apply all five (Recommended)"

One line per item.
- **Title and status:** r2. The status names round 2, Quinn's answers, the one answer that differs (question 4) and the separate signing step.
- **§2's table:** the proposed sentences (P12, the terms paragraph's two, the catalog line) are marked taken by Quinn on 2026-12-02 in place of "Quinn words this", with Quinn's answer above the table.
- **Question 1:** P12a (a) to (g) are each marked taken, with Quinn's answer under the question.
- **Question 2:** taken. The change rides B2's one terms version in v0.4.2 (status, §5 item 3, §6's B2 bullet, §7's intro, T4's label).
- **Question 3:** taken. Material, not a change that costs money; it joins the lawyer's list, which §3 now spells out (§5 item 1, §6's C1 bullet).
- **Question 4:** not taken; Quinn chose "New rule for everyone at once". The recommendation stays as history. §3's README check no longer branches on the terms an account held (r1's item 4 is withdrawn), §5 item 6 and the question say the new rule decides every money-back request from the day the terms version is live and why the case is empty today, the lawyer's list gains the 2026-11-21 charge question, and §8 records the rule under "When it applies".
- **N3:** superseded by Quinn's answer to question 4. The check no longer reads which terms applied, so there is no terms item to put first and no old rule to state.
- **Question 5:** taken as worded. §3's README item 2, the pins, T1, §6's guard bullet (the guard note withdraws its terms-line part; its author records that) and §8's P12b follow.
- **Question 6:** taken. The homepage line is "30-day money-back guarantee on your first yearly charge. Cancel anytime." (§3, T1, §6's B2 bullet, §8).
- **Question 7:** taken. The VISION edit is the main session's, made only after Quinn signs (§3, T5, §8).
- **N1:** question 5's reason gains the sentence saying the guard's "frozen too early" applies only once B2's T3 text is final, the same condition as question 2.
- **N2:** question 5 now says it includes the guard's duplicate line and adds a yearly charge after cancelling or deleting, and says what declining it would leave.
- **N4:** §6's B2 bullet adds the P12b row to D12's table and P12b's sentence to T3. §6's C1 bullet adds a fifth key line (**Quinn words this**), and D2's and D9's counts become five.
- **N5:** T5's VISION scope is `VISION.md:154-157`, and the marker adds the cloud design's Amendment 2026-12-02 in its own form (§3, T5).
- **The guard's notice line:** §3 and §6 carry Quinn's choice, "This refund is for our mistake. It is not a money-back refund.", in place of r1's "This refund is not the money-back guarantee."
- **B2's and C1's answers:** §5 items 3 to 5 and §6's B2 and C1 bullets now say that B2's question 7 is "Not decided yet" and T3 waits for it, that C1 rides v0.4.2's tag (so B2's count gate becomes C1 D6's notice count, and the terms half comes out only if C1 slips), that C1's questions 1 and 4 are answered, and that C1 carries B2's terms half if it comes out.
- **The guard's production deploy** carries #96, #97 and #107, as Quinn accepted in the guard plan. Nothing in this draft changes for it.
- **§8's block:** filled with the wording as taken (P12 as amended, P12a, P12b, "When it applies" and the consequences' words) and the two reviews. It stays UNSIGNED; signing changes only that word and the date line.
