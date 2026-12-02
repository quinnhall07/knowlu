PASS

# Re-review r2: amendment draft, the money-back on the first yearly charge only (2026-12-02)

**Document:** `docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md` (r1, untracked), in the worktree
`.claude/worktrees/v042-money-back` (branch `docs/amendment-draft-money-back-first-charge`, cut from `origin/main` at
`3efddada`). **Mode:** spec/plan review, round 2 of 2, the last. **Reviewer:** `reviewer` (Opus 5.5, high).
**Round 1:** `docs/reports/2026-12-02-money-back-draft-review.md` (FAIL). This file is the only one written.

**Verdict.** Every round-1 finding is closed. Nothing is Critical or Important. The ruling is quoted word for word
and applied as given: the first yearly charge an account ever makes, and renewals not refundable. Every signed
or published sentence the draft quotes matches its file at its line. The proposals change only the words the
ruling needs. The list of places that state or pin the guarantee is complete within the repository. Text held in
Stripe is marked `unverified (Stripe)` and read in T6. The way the change reaches people agrees with B2 and C1.
Five Minor findings are left. Each is a small gap in a reconciliation, a list or a marker, and none changes the
ruling or its words. Round 2 is the last, so each one is listed under **For Quinn** with a recommendation.
Applying all five as worded is the recommendation.

## Round 1, closed

| Finding | Closed | Where in r1 |
|---|---|---|
| I1, the hand check cannot find the first charge | yes | §3 "The cloud README", items 1-4 (lines 142-166); T2 "all four items". The trial's invoice is excluded and a promotion code's $0 invoice counts. Duplicates are left out by the guard's mark or by a hand-refund note. The version is read from `consents`, not `accounts.tos_version`. The Stripe fields are `unverified (Stripe)` and read in T6. One order problem is left (N3). |
| I2, the catalog words outlive a pulled terms half | yes | §5 item 5; §6 B2 bullet (count (a), T7's list `:598-602, :1103`); §6 C1 bullet (D9's carried files) |
| M1, B2 T2's README scope | yes | §6 B2 bullet, T2's README scope and the "no other lane" sentence |
| M2, `:1555` | yes | T5 and the paragraph after §8 cite `:1234-1554`. The file is 1554 lines long |
| M3, the live $0 charge | yes | §5 item 2 (cloud design `:1159-1160`; `HANDOFF.md:115-119`). T6 counts yearly invoices of any amount |
| M4, question 5 against guard question 2 | yes, with residue | Question 5 asks once and marks P12b as a separate ruling (§8). Two gaps remain in how it reconciles with the guard (N1, N2) |
| M5, the guard's notice line | yes | §3 bullet 3; §6 guard bullet ("This refund is not the money-back guarantee.") |
| M6, three missed places | yes | T1 adds the homepage pin and question 5's pin; §3 adds the Stripe-held text, read in T6 |
| M7, signed block given to `docs-keeper` | yes | T5 is the main session's; T5b gives `docs-keeper` only `HANDOFF.md:75, 98` |
| Fact-check (Stripe page and `:45`, C1's "three lines", the homepage line's source, the guard quote, "every app build") | yes | §1, §3, §6, as "What round 1 changed" lists |

## Cites spot-checked (52; all hold)

All are in the `v042-money-back` worktree, except the C1 note, which is in `v042-c1-spec` at `72e858d5`.

| Cite | Holds |
|---|---|
| `site/terms.html:49, :80, :85, :91, :97` (sentences 2 and 7 word for word, heading, "Every condition is in this paragraph"), `:98, :99, :100, :124, :125, :129, :137`; "12 months" occurs only at `:97, :98, :129` | yes |
| `price_catalog.ts:45, :94, :113, :257`; `price_catalog_test.ts:171, :178, :180, :377-385` | yes |
| `stripe-webhook/handler.ts:162-163, :185, :204`; `handler_test.ts:1073, :1100, :1115-1125, :1146`; `billing-jobs/handler.ts:114, :133-136` | yes |
| `billing-checkout/handler.ts:219, :220-224, :229, :270, :280-281, :311-318`; `billing-checkout/handler_test.ts:470-472` | yes |
| `20260910000100_accounts.sql:15, :19, :36-45`; `20260910000300_deletion.sql:2`; `cloud/supabase/README.md:191-195` | yes |
| `app/src/account.rs:24`; `app/tests/ui_wizard.rs:307-316, :616-629`; `engine/tests/site.rs:55-59, :816, :935` | yes |
| Cloud design `:437-441, :1045-1046, :1068, :1095-1098, :1149-1151, :1159-1160, :1172-1174, :1253-1254, :1263, :1273, :1316, :1357-1365, :1369-1373, :1429-1440, :1451, :1519-1520`; end of file `:1554`; Amendment 2026-11-17 opens at `:1234` | yes |
| B2 note `:531-541, :562-568, :575-577, :594-602, :626-627, :948, :1097-1099, :1103, :1115-1121, :1320-1325, :1332-1335` | yes |
| C1 note `:119-125, :193-198, :254-255, :320-327, :482-486, :503` | yes |
| Guard note `:230, :262-264, :369, :387, :504-505, :555, :558, :567-571, :583, :911-917, :921-923`; rejoin note `:39, :43-44, :144, :602-611` | yes |
| `VISION.md:154-155`; `HANDOFF.md:37-38, :75, :98, :115-119, :150-155, :173-174`; legal note `:118-120, :241-247, :651`; pricing note `:410-414`; S1 report `:30`; `site/index.html:419-420, :425, :447` | yes |

**Completeness (searched again).** I searched for "money-back" and "money back", `moneyBack`, "each yearly charge",
"any renewal", "first one or", "forgotten renewal", "guarantee" and "refund" across the worktree.
`docs/reports/` was excluded because reports are records. No live statement or pin is missing from §3:
- Every code hit is listed.
- Every cloud-design line is listed (`:993, :1045, :1068, :1084, :1095-1098, :1142, :1149-1150, :1172, :1180,
  :1191, :1211, :1316, :1357-1363, :1393, :1420, :1451`).
- `site/subscribed.html` and `app/static` carry no money-back words.
- P13's gift year is "not a promotion code" (cloud design `:1099-1103`), so P12a (f) does not reach the deferred
  gift lane.
- The only mention the draft does not name is the rejoin note's `:81`. It restates P9 ("on yearly, the
  money-back"), which §4 already reads as P12 as amended. Nothing needs to change there.

## Minor

### N1. Question 5 takes over the guard's terms line without answering the guard's reason for putting it later

**Where:** draft, Questions, item 5 (lines 432-437); §6 guard bullet 2 (lines 295-297).
**Conflicts with:** guard note `:915-917`. It recommends the yearly-duplicate line go "into the terms change after
B2's", because "B2's text is frozen too early for a new line to join it (C1 note D6 and D2; B2 note D12)". Question
5 recommends the opposite, inside B2's version. Its reason does not touch the guard's.
**Scenario:** Quinn reads the guard note's question 2 and this draft's question 5 side by side. One recommends
after B2, citing a freeze, and the other recommends inside B2, without mentioning the freeze. If Quinn trusts the
freeze, they decline question 5. P12b then waits for a later terms version, and the whole draft, which rides B2 on
the same timing premise, looks unsound too. In fact the premise holds. B2's T3 has not started (B2 `:1099`), and
"The terms text is final when it goes out" (C1 D6, `:196-198`). The draft's own §5 item 3 already says so.
**Fix:** add one sentence to question 5's reason: the guard's freeze applies only once B2's T3 text is final, which
is the same condition question 2 sets for this whole change (§5 item 3). Before that point, the line can join B2,
and after it, both P12b and this change move to the next version together.

### N2. P12b is wider than the guard's question 2, so "the same terms line" overstates it

**Where:** Questions, item 5 (line 432: "This is the same terms line the guard's question 2 asks for"); proposed
sentence (lines 429-431).
**Conflicts with:** guard note `:911-914`. Its question asks only about a yearly **duplicate**. P12b also restores
cover for "a yearly charge that came after you had cancelled or deleted your account", a case the guard never
asks about.
**Scenario:** Quinn declines question 5, expecting the guard's question to keep the yearly-error line, which §6
guard bullet 2 says it will. The guard's question then covers only duplicates. A yearly charge made after a
delete that raced the cancel (guard note `:505`, the delete race) has no refund promise at all, and nothing left
open asks Quinn about it. Under P12 as signed, the money-back covered that charge. Under the ruling it is a
renewal and is not covered.
**Fix:** reword line 432 to "This includes the terms line the guard's question 2 asks for, and adds a yearly charge
after cancelling or deleting". Then say what declining question 5 leaves: the guard's question keeps the duplicate
line, and the after-cancel or after-delete yearly case has no terms line.

### N3. The README check applies the new rule before it checks which terms applied

**Where:** §3 "The cloud README", items 3 and 4 (lines 162-166); T2 ("all four items").
**Conflicts with:** question 4's recommendation (lines 420-423) and §5 item 6. A charge keeps the guarantee of the
terms the account held on the day of the charge. Under the 2026-11-21 terms, that guarantee covers any yearly
charge, with one money-back per account in any 12 months.
**Scenario:** Quinn takes question 4, and an outside account on the 2026-11-21 terms asks for the money-back
within 30 days of its first renewal. Quinn works through the bullet in order. Item 3 says the charge is covered
"only if it is the earliest yearly invoice". The renewal is not the earliest, so Quinn refuses it before reaching
item 4. The old terms promised that refund. In the reverse case, item 4 says "the old rule applies" but does not
say what the old rule is. If Quinn applies the old rule without its 12-month limit, an account that already had a
money-back could be refunded a second time.
**Fix:** make the terms check item 1. Read the version held from `consents`, and if it is older than the version
that carries this change, apply the old rule: any yearly charge within 30 days, and no second money-back within
12 months of one already given. Only for an account on the new version do the invoice items follow (which
invoices count, the duplicates left out, the earliest left).

### N4. If question 5 is taken, its sentence is missing from B2's D12 table and C1's key

**Where:** §6 B2 bullet (line 317: "D12's table gains the two `:97` rows from §2, and the homepage rows if question 6
is taken"); §6 C1 bullet (lines 330-331, one fourth line).
**Conflicts with:** T3 (line 352), which adds "question 5's sentence after `:98`", and T1 (line 350), which pins it.
B2 D12's table is the list of B2's terms changes (B2 `:531-541`), and C1's key lines are "drawn from B2 D12's table"
(C1 `:119`).
**Scenario:** Quinn takes question 5. T3 adds the P12b sentence to `site/terms.html`. B2's T3 reviewer checks the
page against D12's table, finds a sentence the table does not list, and either flags it as out of scope or lets it
through. Either way, C1's panel and the one email describe the version without its new refund promise. A student
then accepts terms whose list of changes leaves one change out.
**Fix:** in §6, B2's D12 table also gains the P12b row after `:98` if question 5 is taken. C1's key either gains a
fifth line (**Quinn words this**) or the C1 bullet says why a change that only adds a refund needs no line. The
recommendation is a fifth line, because the key lists every terms change in the version.

### N5. VISION's amendment marker would credit the new words to the old amendments

**Where:** §7 T5 (line 354: "`VISION.md:154-155` (Quinn's exact words only)"); Questions, item 7.
**Conflicts with:** `VISION.md:156-157`: "*(amended 2026-11-27, the cloud design's Amendments 2026-11-10 and
2026-11-17, signed by Quinn)*". The marker sits right after the sentence that changes.
**Scenario:** Quinn takes question 7, and the main session edits only lines 154-155. The line now reads "on an
account's first yearly charge" under a marker that cites 11-10 and 11-17. Both of those amendments say "each yearly
charge" (cloud design `:1149-1150`, `:1316`). A later planner who checks the line against its cited authority
finds a contradiction and either reverts the line or opens a needless question.
**Fix:** T5's VISION scope becomes `VISION.md:154-157`. The marker adds the cloud design's Amendment 2026-12-02, in
the form the marker already uses.

## Checked and clean

- **The ruling.** Both quotes in §1 and §8 match the dispatch character for character. Nothing ruled is asked
  again: questions 1-7 ask about readings, timing, materiality, old charges, a separate ruling, the homepage
  and VISION. The proposed terms drop "ever", but sentence 7 ("any yearly charge after your account's first")
  keeps its meaning, and P12 and P12a keep Quinn's phrase.
- **Fewest words.** Terms sentences 2 and 7 change. The heading and "Every condition is in this paragraph" stay,
  so `site.rs:935` still holds. P12 loses only the renewal clause, the "forgotten renewal" clause and the 12-month
  sentence. Its last two sentences stay. The catalog line keeps its no-stop form (`price_catalog.ts:45, :257`).
  Each case in P12a that narrows the guarantee ((b), (c), (f)) can be read from the terms paragraph as worded,
  under 16 CFR 239.3.
- **Nothing beyond the ruling.** P8, P9, P15 (a)-(d), the under-18 refund, refunds the law requires and Link's own
  policy are named as unchanged, and their cites hold. P12b is set apart as a separate ruling (§8).
- **B2 and C1.** The change is material, so the 14-day email and the ask apply (`terms.html:137`). It uses one
  version and one email (B2 Q14). The page publishes at the tag and the billing functions deploy after it, with no
  billing deploy from `main` in between (B2 `:562-568`, `:575-577`). "Applies to you" means acceptance (C1 D6).
  C1's key gains one line and its counts move from three to four (D2 `:119`, D9 `:324`, Q4 `:503`). The pull-out
  and revert lists carry the catalog line.
- **Roles.** These match the dispatch's map:
  - each note's planner: Opus 5.5 at xhigh;
  - `reviewer`, `test-writer`, `console-ui`, `cloud-engineer` and `integrator`: Opus 5.5 at high;
  - `contract-engineer` and `contract-reviewer`: Opus 5.5 at xhigh;
  - `docs-keeper`: Sonnet 5.5 at high.

  Nothing delegated runs on Fable. Signed text, VISION, the production count, the email, the deploys and every
  refund are the main session's or Quinn's, each marked **[Quinn's word]**.
- **Invariants and contracts.** No engine or vault format is touched, and neither is any frozen fixture.
  `TOS_VERSION` moves only in T4's contingency, through `contract-engineer` and `contract-reviewer`. No
  credential, token or student content is involved. T6 ends with a live run on staging through the DOM, in a
  scratch profile on a scratch vault.

## For Quinn

Round 2 is the last. Each item is a small fix the draft's planner can apply as worded once you say yes.

1. **N1:** should question 5 say that the guard's "frozen too early" applies only once B2's terms text is final,
   the same condition as question 2? *Recommendation:* yes, one sentence, so the two notes stop recommending
   opposite timings for the same line.
2. **N2:** should question 5 say that P12b also covers a yearly charge after cancelling or deleting, which the
   guard never asked about? *Recommendation:* yes. Declining question 5 then knowingly leaves that case with no
   terms line.
3. **N3:** should the hand check read which terms applied first, and state the old rule in full (any yearly charge,
   one per 12 months)? *Recommendation:* yes, so an account on the 2026-11-21 terms is never refused a refund
   those terms promised.
4. **N4:** if you take question 5, should its sentence join B2's D12 table and C1's key as a fifth line?
   *Recommendation:* yes, so the panel and the email list every change you ask students to accept.
5. **N5:** should the VISION edit also update its amendment marker to cite Amendment 2026-12-02?
   *Recommendation:* yes, so the line's cited authority says what the line says.
