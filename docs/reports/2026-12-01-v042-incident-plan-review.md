FAIL

Dispatch verdict: **PASS WITH FIXES.** Every finding below closes by changing the wording as given. Nothing needs redesigning, and no fix touches a contract-list file.

# Review: the incident plan (C14), v0.4.2

Reviewer (Opus, high), 2026-12-01. Diff `git diff origin/main...HEAD` on `docs/v042-incident-plan`
(55e7a4dd, 682de090): `docs/reference/incident-plan.md` (new, 99 lines) and two README rows. No
contract-list file is touched. Sources checked: the C14 row and section 8 of
`docs/specs/2026-11-17-legal-pages-rewrite.md`, `site/privacy.html:56, 110, 206, 226-229`, `site/terms.html`
("Ending it", "Notices"), `docs/reports/2026-11-17-legal-pages-audit.md` (row P:160, gap 7, section 5, section 6),
`HANDOFF.md:172`, and roadmap 5.8 and its owed list (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1125, 1200`).

The plan does most of this well. Kentucky is handled exactly as the spec handles it: KRS 365.732, the
security duty and the consumer data protection act are all marked unverified, as spec section 8 item 7 marks them.
The 30-day and 45-day figures, and the 1,000-resident attorney-general threshold, are what the audit says. The notice
contents match the page word for word. No person, account id, machine or credential is named. The file is LF.

## Findings

### Important

**I1. `docs/reference/incident-plan.md:47-48`: the Alabama security duty is carried over from the audit's Alabama-entity assumption (check 1).**
The audit wrote gap 7 while it was still recommending an Alabama LLC under Alabama law (audit section 4, Q1 and Q5).
The spec has since moved the security duty to Kentucky: see its appendix row "Gap 7: security duty | C14 and lawyer list
item 7 (Kentucky)", and lawyer item 7, "any Kentucky reasonable-security duty now that the entity is in Kentucky (m4,
audit gap 7)". The plan still says "Alabama also requires reasonable security (Ala. Code section 8-38-3)" as a
current, unqualified duty on Knowlu. It also leaves out that the audit's own section 6 sends "Breach clocks by state,
and the Alabama § 8-38 security programme" to the lawyer. The audit gives no source link for § 8-38-3 or for the
1,000-resident notice either; its Alabama links are about the APDPA.
*Failure:* a reader takes Alabama's security programme as the duty that governs KNOWLU LLC, and nobody asks the
Kentucky question at the lawyer read, or asks it only as an afterthought.
*Fix:* replace lines 47-48 with:
> - Alabama's limit is **45 days**, with notice to the attorney general above 1,000 residents (audit, gap 7). The
>   audit also names Alabama's reasonable-security duty (Ala. Code section 8-38-3). It wrote that when the business
>   was assumed to be in Alabama, and since KNOWLU LLC is in Kentucky, the spec puts the security duty under
>   Kentucky (spec section 8, item 7). Whether the Alabama duty reaches a Kentucky LLC holding Alabama residents'
>   information is **[unverified]**.

and add after line 46's bullet list item, or as a sentence closing the section:
> - The audit sends breach clocks by state, and the Alabama § 8-38 programme, to the lawyer (audit section 6), and
>   the spec sends the 45-day promise for everyone with them (spec section 8, item 7). Every figure in this
>   section is the audit's reading until the lawyer has read it.

**I2. `docs/reference/incident-plan.md:22`: "That time starts every clock below" is stated as law, and the sources do not say it (check 1).**
The privacy page starts *its own* 45 days at "after we determine it" (`site/privacy.html:229`). None of the three sources
says when a *state's* clock starts. Several state statutes are commonly read to run from discovery, or from reason to
believe, not from a determination. That reading is unverified here, which is the point.
*Failure:* a breach is discovered on day 0, and the determination is written on day 10. For a student in a state whose
30 days run from discovery, the plan's clock puts the deadline at day 40, and the student is told late while the plan
says it was kept.
*Fix:* replace "**That time starts every clock below** ("after we determine it")." with:
> **That time starts the privacy page's 45 days** ("after we determine it"). When each state's clock starts
> (discovery, reason to believe, or determination) is **[unverified]**. Until it is checked, every state clock
> counts from the time in the opening record.

**I3. `docs/reference/incident-plan.md:82-86, 95-96`: moving the mailbox would make a privacy-page sentence false (check 2).**
`site/privacy.html:110` says: "Mail to those addresses passes through Cloudflare's email routing and is kept in a mailbox
Google hosts." The plan moves all three addresses to a new business mailbox and puts "Move the three addresses onto it"
on Quinn's list, with nothing about the page.
*Failure:* the move happens, the page still names Cloudflare and Google as where the mail goes, and the processor statement
is false from that day on. Correcting it is a privacy-page change, which CLAUDE.md sizes as Contract. If it counts as a
new processor, it is also a `PRIVACY_VERSION` decision, and the page must ship in a release before the move.
*Fix:* add to "The three addresses and the mail rule", after "...they become aliases of it.":
> If the new mailbox is not hosted where the privacy page says (Cloudflare's routing, a mailbox Google hosts),
> the page changes first, in a release, under the Contract workflow, and the move waits for that release to deploy.

and change line 96 to:
> - Move the three addresses onto it, once the privacy page names where its mail is kept.

**I4. `docs/reference/incident-plan.md:31`: "the state of what was exposed" invites a copy of student data (check 3).**
Line 69 says no student content goes into the record, and line 63 leaves the record's retention undecided. "Keep
evidence: ... the state of what was exposed" can be read as a snapshot of the exposed rows.
*Failure:* a responder exports the exposed table (events, mail found, issue reports) "as evidence" into a private file
with no deletion date. That breaks the plan's own line 69 and the privacy page's retention list
(`site/privacy.html`, "How long we keep it"), and a later deletion request never reaches the copy.
*Fix:* replace line 31 with:
> 3. Keep evidence: logs, the report itself, and a description of what was exposed (which tables, how many rows,
>    from when to when), never a copy of student data. Do not delete anything to tidy. The retention limits
>    the privacy page states still apply.

### Minor

**M1. `docs/reference/incident-plan.md:58-59`: the page is quoted as saying more than it does (check 2).** The page promises
each student "the shortest that applies to you" (`site/privacy.html:229`). Using the earliest deadline for everyone is
the plan's own, stricter rule. The page does not say it.
*Fix:* "If students in several states are affected, the earliest deadline governs all of them. This is stricter than the
page, which promises each student the shortest clock for their own state."

**M2. `docs/reference/incident-plan.md:84`: security@ must still reach the security person "directly".** The page says
security@ "reaches the person responsible for security at Knowlu directly" (`site/privacy.html:228`). Line 97 allows the
security person and the person who answers support@ to be different people, and all three addresses become aliases of
one mailbox.
*Failure:* security reports land in a mailbox that the support reader triages first.
*Fix:* add after "they become aliases of it.": "Mail to security@ reaches the person responsible for security directly, as
the page promises, and does not wait on whoever reads support@ and hello@."

**M3. `docs/reference/incident-plan.md:29-30`: "lock the account" is ambiguous against the terms.** The terms
("Ending it", `site/terms.html:124`) let Knowlu act without emailing first only "where an account is doing active harm".
*Fix:* "...or lock the account involved (one of ours, or a student's that is doing active harm, as the terms'
*Ending it* allows). A student's account is locked, never closed or purged, and the student is told."

**M4. `docs/reference/incident-plan.md:65`: "to whom" could put student addresses into the record,** against line 69 ("it
names the kind and the count"). *Fix:* "each notice sent (to which group and how many, or to which attorney general;
when; from which address)".

**M5. `docs/reference/incident-plan.md:91`: the mail rule ends on a semicolon (check 5).** Its wording otherwise matches
the C14 row (n4): its owner is the person who answers support@ and hello@, it deletes a waitlist address once the
invite is sent or its owner asks to come off the list, and it uses waitlist addresses for nothing but the invite.
*Fix:* end item 2 with a period: "2. uses waitlist addresses for nothing but the invite."

## The rest of the checks

- **Check 3, the operational steps.** Stopping the exposure, keeping evidence, the private record and the daily
  rereading of the breach decision are safe to keep as the plan's own procedure, with I4, M3 and M4 applied. None of
  them is presented as a legal requirement: each sits under "The first hour", "The first day" or "What is recorded",
  never under "The clocks". The daily rereading leans the safe way: the opening-record clock from I2 is what stops a
  delayed determination from moving a deadline.
- **Check 4, rule 1.** No person, account id, machine or credential is named. The mailbox is a placeholder, "[the
  business mailbox, Quinn's to name]", in all four places, and the security and support owners are kept to the
  private record (line 97).
- **Check 5.** The owner and the two duties match the C14 row (M5 is punctuation only). The pilot gate on line 86
  matches the roadmap's owed list (`roadmap:1125`).
- **Check 6.** Both files are `i/lf w/lf`, and the new file has no CR. Both README rows are accurate: `docs/reference/`
  now holds app, engine-commands, incident-plan, price-change and toolchain, and the incident plan is the one added.
- **Kentucky.** It matches the spec exactly (KRS 365.732, the security duty and the consumer data protection act are
  all unverified, item 7) and `HANDOFF.md:172`. The only Alabama carry-over is I1.
- **Not checked.** I did not test any statute against outside sources. Every legal reading above is about what the
  sources say, not about the law.

## Filing

This report is left uncommitted for the controller. The dispatch asked for a commit, but this reviewer's rules allow no
`git add` or `commit`.
