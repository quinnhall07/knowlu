FAIL

# Review r1: amendment draft, the money-back on the first yearly charge only (2026-12-02)

**Document:** `docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md` (r0, untracked), in the worktree
`.claude/worktrees/v042-money-back` (branch `docs/amendment-draft-money-back`, cut from `origin/main` at `3efddada`).
**Mode:** spec/plan review, round 1 of 2. **Reviewer:** `reviewer` (Opus 5.5, high). Nothing else was edited.

**Verdict.** The ruling is quoted word for word from the dispatch and applied as given (first yearly charge only,
renewals not refundable). Every signed and published sentence quoted was checked against its file and line and
matches. The proposed changes to the terms, P12 and the catalog change only the words the ruling needs. The
search for places that state the guarantee is complete within the repository. Two Important findings block
execution as written. The hand check the README would gain cannot find the "first yearly charge" the way P12a
defines it (I1). B2's revert and pull-out paths leave the new catalog words in place while the old terms come
back (I2). Six Minor findings follow.

## Cites spot-checked (38; one wrong)

All in the `v042-money-back` worktree unless named.

| Cite | Holds |
|---|---|
| `site/terms.html:97` (sentences 2 and 7, heading, "Every condition is in this paragraph") | yes, word for word |
| `site/terms.html:7, :17, :48, :49, :78-81, :85, :91, :98, :99, :100, :124, :125, :129, :137, :139` | yes |
| `price_catalog.ts:45` (stale "Stripe's page adds the terms link"), `:94`, `:113`, `:257` | yes |
| `stripe-webhook/handler.ts:162-181, :204`; `billing-jobs/handler.ts:114, :133-136` | yes |
| `billing-checkout/handler.ts:220-224, :270, :311-318, :337-350` | yes |
| `20260910000100_accounts.sql:19`; `20260910000300_deletion.sql:2`; `README.md:191-195` | yes |
| `site/index.html:419-420, :425, :447`; `site/privacy.html:127` | yes |
| `engine/tests/site.rs:55-59, :816, :935`; `price_catalog_test.ts:171, :180, :283-375, :377-385` | yes |
| `handler_test.ts:1073, :1100, :1115-1135, :1118-1125, :1146`; `ui_wizard.rs:307-316, :616-629`; `ui_plans.rs:19-34`; `account.rs:24` | yes |
| Cloud design `:439, :1083-1087, :1095-1098, :1149-1151, :1172-1174, :1253-1254, :1267-1268, :1273, :1316, :1361, :1369-1373, :1419-1431, :1433-1440, :1451, :1519-1520` | yes |
| Cloud design `:1234-1555` and "the signed block after `:1555`" (§7 T5, §8) | **no**: the file ends at `:1554` (M2) |
| B2 note `:531-541, :562-568, :575-577, :594-602, :626-627, :948, :1097-1099, :1115-1121, :1320-1325, :1332-1335` | yes |
| C1 note (worktree `v042-c1-spec`, `72e858d5`) `:119-125, :193-198, :254-255, :320-327, :482-486, :503` | yes |
| Guard note `:230, :262-264, :369, :387, :504, :911-917, :921-923`; rejoin note `:39, :43-44, :144, :602-611` | yes |
| `VISION.md:154-155`; `HANDOFF.md:37-38, :75, :98, :115-119, :150-155, :173-174` | yes |
| Legal note `:118-120, :241-247, :745-748, :937`; v0.4.0 design `:36-38`; v0.4.1 pricing `:74-75, :397-398`; roadmap `:2035` | yes |

**Completeness.** I searched for "money-back", "money back", `moneyBack`, "guarantee", "each yearly charge", "any
renewal", "first one or", "12 months" and "refund" across `site/`, `app/`, `engine/tests/`, `cloud/`, `docs/`,
`VISION.md` and `HANDOFF.md`. The draft's §3 list covers every live statement and pin. It does not list the
mentions in `docs/plans/2026-11-17-v0.4.0-new-ui-plan.md` (`:308, :318, :801, :837`) or in
`docs/plans/2026-11-19-v041-pricing-plan.md` (`:350, :401, :821, :1259`). Those are lane records, like the v0.4.1
note the draft already leaves alone, so they need no change. No `app/static` string carries the guarantee. Text
held in Stripe outside the repository is not covered (M6).

## Important

### I1. The README's new hand check cannot find P12a's "first yearly charge"

**Where:** §3 "The cloud README" (draft lines 125-128); §7 T2 (`cloud/supabase/README.md:194-195`); P12a (a), (e) and (f).
**Conflicts with:** `billing-checkout/handler.ts:229` (`subscription_data[trial_period_days]`). Every first
subscription is a trial (`:318`), and Stripe opens a trial with a $0 invoice that it marks paid. Also
`20260910000100_accounts.sql:15` (`accounts.tos_version` is a single column that is overwritten) against `:36-44`
(the `consents` table holds the history).
**Rule:** the hand check is the only thing that enforces P12a until the webhook learns of refunds (cloud design
`:1433-1440`). P12a says Knowlu signs P12 and the check applies it.

The check reads: "the charge must be the account's first paid yearly invoice on its Stripe customer, leaving out a
subscription the guard marked `knowlu_duplicate` … and the account must have held the new terms version on the day
of the charge". It fails four ways:
1. **The trial (P12a (a)).** A student starts the yearly trial. Stripe records a $0 `subscription_create` invoice,
   marked paid. Fourteen days later the student pays $84.37 and asks for the money-back on day 10. Read literally,
   Quinn finds the $0 trial invoice as the "first paid yearly invoice", so the $84.37 charge is not first, and the
   refund is refused. That breaks (a) and the published promise.
2. **A free first year (P12a (f)).** If "paid" is instead read as "money taken", a $0 promotion-code first year is
   skipped, and the renewal after it is treated as the first yearly charge and refunded. That breaks (f) and
   "Renewals are not refundable". (a) and (f) both turn on a $0 yearly invoice, so the check has to say which $0
   invoices count. For example: the trial's invoice (`billing_reason` `subscription_create` with the subscription
   trialing) never counts, and a $0 invoice under a promotion code does.
3. **A duplicate refunded by hand (P12a (e)).** (e) covers any yearly charge "Knowlu refunds because it charged the
   account twice". The check keys only on the guard's `knowlu_duplicate` mark. A duplicate the guard never saw is
   refunded by hand and carries no mark (guard note `:505`, the delete race; P15 (b)-style double charges; P12b if
   question 5 is taken). That duplicate is then counted as the first yearly charge, and the student's real
   guarantee is refused.
4. **"The terms the account held on the day of the charge."** `accounts.tos_version` holds only the latest
   version. A 2026-11-21 account renews in December 2027 after accepting the new version in v0.4.2. The column
   shows only the new version and cannot answer which version was held on any earlier date, for example when a
   question-4 account is reviewed. The history is in `consents` (`kind = 'tos'`, `version`, `accepted_at`).

**Fix:** reword the bullet's check in §3 and T2's scope:
- name what makes a yearly invoice count: amount and `billing_reason`, the trial invoice excluded, a $0
  promotion-code invoice included;
- exclude any yearly charge refunded as Knowlu's double charge, whether the guard marked it or a note on the
  hand refund records it, and have a hand refund under (e) or P12b record that note;
- read the version held from `consents` (the latest `tos` row with `accepted_at` on or before the charge), not
  from `accounts.tos_version`.

### I2. B2's pull-out and revert paths leave the new catalog words without the terms that carry them

**Where:** §5 item 5; §6 "B2" and "C1" bullets; §7 T2.
**Conflicts with:** B2 note `:594-597` (count (a): "the terms half leaves the PR before merge: `site/terms.html`,
`TOS_VERSION`, `TERMS_VERSION` and the terms pins all stay as they are"), `:598-602` and `:1104` (T7, the terms
revert: `site/terms.html`, `account.rs:24`, `price_catalog.ts:94`, the terms pins), and C1 note `:320-327` (the files
C1 carries when B2's terms half is pulled). None of these lists names `price_catalog.ts:113` or its test values.
**Rule:** the change reaches people through the terms and the C1 ask (§5 item 1; terms `:137`), and the offer must
never state a rule the published terms do not (§5 item 4, the draft's own aim).

**Scenario:** this change rides B2. T2 moves `WORDS.moneyBack` to "…on your account's first yearly charge". Count
(b) finds an account that is not Quinn's, C1 is not in the tag, and T7 merges. T7 restores `site/terms.html` to
2026-11-21, which promises the money-back on "the first one or any renewal". T7's list does not touch
`price_catalog.ts:113`. The tag then deploys the three billing functions (B2 `:562-568`). The Subscribe step and
every yearly confirmation now state a narrower guarantee than the binding terms. They do so with no 14-day email
and no ask for the narrower rule, and under 16 CFR 239.3 two published statements of one guarantee now disagree.
Count (a) fails the same way: the terms half "stays as it is", while T2's catalog line, which the draft places in
B2's T2 and not in the terms half, merges.

**Fix:** state in §6's B2 bullet that `price_catalog.ts:113`, `price_catalog_test.ts:171, 180` and
`handler_test.ts:1073, 1100` belong to B2's terms half. They join count (a)'s "stay as they are" list and T7's file
list. State in §6's C1 bullet that they join D9's carried files. §5 item 5 then says that the catalog line moves
only with the page.

## Minor

### M1. B2's T2 says the README has no third editor in v0.4.2

**Where:** §7 T2 (`cloud/supabase/README.md:194-195`); §6 "B2" bullet.
**Conflicts with:** B2 note `:1098`. T2 edits the README "in its Google connection and Forwarded mail sections
only … The guard's T4 edits the same file's Billing section, `:149-207` … no other v0.4.2 lane edits the file."
**Scenario:** this change rides B2's T2 and adds a Billing-section edit. B2's own task text still scopes T2 out of
Billing. A `cloud-engineer` following B2's plan either skips the money-back bullet, so the hand check never lands,
or edits the section B2 says only the guard touches, without the rebase rule. **Fix:** add to §6's B2 bullet that
T2's README scope gains the Billing section's "A refund by hand" bullet, and that the "no other lane" sentence
names this change.

### M2. The cloud design ends at `:1554`, not `:1555`

**Where:** §7 T5 ("the signed block after `:1555`"); the paragraph after §8 ("`:1234-1555`").
**Scenario:** T5's `docs-keeper` looks for line 1555, finds none, and has to guess where the block goes. A Sonnet
pass is the one most likely to place it wrongly. **Fix:** cite `:1234-1554`, and "at the end of the file, after
Amendment 2026-11-17's last line (`:1554`)".

### M3. The repository does record a live $0 charge, and (f) makes it matter

**Where:** §5 item 2 ("The repository does not record one").
**Conflicts with:** cloud design `:1159-1160` ("the only live charge so far was at $0") and `HANDOFF.md:115-116` (the
pre-tag proof used "a promotion code Quinn supplied").
**Scenario:** under P12a (f), a $0 yearly charge under a promotion code is an account's first yearly charge. If
T6's count reads only non-zero yearly charges, it misses that one. It is Quinn's, so nobody loses money today, but
the count would not test (f) the way the README check will apply it. **Fix:** say that the repository records one
live $0 charge whose plan it does not name, and have T6 count yearly invoices of any amount, separating the trial's
$0 invoice from a promotion code's.

### M4. Question 5 adds a refund promise the ruling did not make, and asks guard question 2's terms line a second time

**Where:** Question 5; §6 guard bullet 2; §8 "[P12b, only if question 5 is taken]".
**Conflicts with:** the dispatch ("nothing beyond the ruling is amended") and guard note `:911-917`. The guard's
question 2 already asks Quinn for a yearly-duplicate terms line and recommends it go "into the terms change after
B2's".
**Scenario:** Quinn answers the guard's question 2 as recommended (a line after B2's change) and this draft's
question 5 as recommended (a line inside B2's change). The two answers disagree on the release, and two planners
each write a yearly-error sentence. Separately, P12b would put a new refund promise (a yearly charge after
cancelling or deleting) into a signed amendment whose authority is a ruling that only narrowed the guarantee.
**Fix:** keep the finding that the ruling removes cover for a double yearly charge; it is correct and useful. Ask
Quinn once: either this draft's question 5 replaces the guard's terms-line part, and the guard note withdraws it,
or the reverse. Mark P12b as a separate ruling that the amendment records, not a reading of this one.

### M5. The guard's notice line stays, but for some accounts it implies a guarantee they no longer hold

**Where:** §3 "Emails and notices", bullet 3; §6 guard bullet 4 (guard note `:369, :387`).
**Scenario:** a returning yearly subscriber, P12a (c), whose first yearly charge was years ago, is charged a
yearly duplicate. The guard refunds it, and the notice says "This refund does not use your yearly money-back
guarantee." The student reads this as holding a guarantee on the kept charge, writes in within 30 days, and is
refused under (c). The draft calls the line "still true under (e)". It is true as a statement of what the refund
does, but it misleads this student. **Fix:** in §6, have the guard's planner reword the line to "This refund is not
the money-back guarantee.", which is true for every account, or say why the current line is kept.

### M6. The pins and the search miss three places

**Where:** §3 "Tests and pins" and T1; §3's search scope.
**Scenarios:**
- (a) Quinn takes question 6, and T3 changes `site/index.html:425, :447`. Nothing in `site.rs` pins the homepage's
  money-back words (`:55-59` only lifts the "guarantee" ban), so a later site edit can restore "on the yearly plan"
  without a red test.
- (b) Quinn takes question 5, but T1's list pins only "the two proposed sentences", so the new yearly-error
  sentence is unpinned.
- (c) Text held in Stripe was not searched: the product descriptions Checkout shows, and the Customer Portal's
  policy or terms links. If either still says "each yearly charge", a student reads the old rule on Stripe's page.

**Fix:** T1 adds a homepage pin when question 6 is taken and a pin for question 5's sentence when it is taken. T6's
Dashboard read checks the live and sandbox product descriptions and the Portal's policy fields for the guarantee,
and §3 marks this `unverified (Stripe)` until then.

### M7. T5 gives the signed amendment block to `docs-keeper`

**Where:** §7 T5.
**Conflicts with:** CLAUDE.md's table (`docs-keeper`: "HANDOFF, docs/reference, ledgers") and its no-fit ladder
("could a silent error … move money": Opus). Every earlier amendment was added to the cloud design by the
controller or the planner, for example `:437-441` ("Written by the controller").
**Scenario:** a Sonnet pass pastes the block and normalises a quote or a bracket, for example "an account ever
makes" to "an account makes". The authority spec then carries words Quinn did not sign, and the money rule's text
drifts from the terms. **Fix:** the main session or the planner (Opus 5.5, xhigh) appends the signed block exactly
as signed. `docs-keeper` keeps `HANDOFF.md:75, 98`. VISION's line stays a Quinn's-word edit made by the main
session.

## Checked and clean

- **Vision.** The change makes a price promise more honest: the offer will no longer promise "each yearly charge"
  to accounts the terms exclude. It pulls in nothing deferred. CLAUDE.md's Direction line does not mention the
  money-back.
- **Authority.** It amends only P12 and the two lines that restate it (`:1149-1150`, `:1316`). P8, P9, P15, the
  under-18 refund, refunds the law requires and Link's own policy are named as unchanged, and the cites hold.
  VISION commitment 5 is not touched.
- **The ruling.** Both quotes match the dispatch exactly. Nothing ruled is asked again (questions 1-7 ask about
  readings, timing and wording). P12a (b) and (c) follow "ever makes". (e) and (g) favour the student and are put
  to Quinn.
- **Fewest words.** In the terms: sentence 2 loses "a yearly charge, the first one or any renewal" and gains "the
  first yearly charge your account makes", and sentence 7 is replaced. The heading and "Every condition is in this
  paragraph" stay, so `site.rs:935` still holds. The catalog line keeps its no-stop form (`price_catalog.ts:44-46,
  257`).
- **How the change reaches people.** It agrees with B2 and C1 except for I2:
  - the change is material, with a 14-day email and an ask;
  - it uses B2's one version and the one email (B2 Q14);
  - the page goes first and the functions after the tag, with no billing deploy from `main` in between
    (B2 `:575-577`);
  - "applies to you" is read as acceptance (C1 D6);
  - C1 gains a fourth key line and stays second.
- **Roles.** Every task names the map's model and effort. Nothing is delegated to Fable. Quinn's word gates T0, T3,
  T5, the email, the production deploy and every refund.
- **Invariants and contracts.** No engine or vault format is touched, and no frozen fixture. `TOS_VERSION` moves
  only in T4's contingency, through `contract-engineer` and `contract-reviewer`. No credential or student content
  is involved.
