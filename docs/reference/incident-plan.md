# Incident plan (C14)

The privacy page (`site/privacy.html`, "Security, and what happens if it fails") promises notice "within
the shortest time the law where you live requires, and in no case later than 45 days" after we determine
a breach has reached information about a student. This page is how that promise is kept. Its requirement
is the C14 row of `docs/specs/2026-11-17-legal-pages-rewrite.md`; the state clocks come from
`docs/reports/2026-11-17-legal-pages-audit.md` (gap 7, and its table row on the breach notice).

**[unverified]** marks a legal point the sources themselves mark unverified or do not state. None of this
is legal advice, and the lawyer list (spec section 8, item 7) is where the open points go before the first
pilot student or paid sale.

## What counts as an incident, and who decides

An incident is any event in which information about a student may have reached someone who should not
have it: a leaked or misused key, a database or backup exposed, a mailbox taken over, a report to
security@ of a way in that was used. A report of a way in that was not used is a fix, not an incident,
but it is still answered by a person.

The person responsible for security at Knowlu decides whether an incident is a **breach** (information
about a student reached someone who should not have had it). The decision is written down with the time
it was made. **That time starts the privacy page's 45 days** ("after we determine it"). When each state's clock starts
(discovery, reason to believe, or determination) is **[unverified]**. Until it is checked, every state clock
counts from the time in the opening record. The decision is never put
off to wait for more facts: if it is not yet known, the record says "not yet determined" and why, and is
reread at the end of each day.

## The first hour

1. Write the opening record (below): the time, who reported it and how, what is known.
2. Stop the exposure: revoke or rotate the key or session involved, take the path offline, or lock the
   account involved (one of ours, or a student's that is doing active harm, as the terms'
   *Ending it* allows). A student's account is locked, never closed or purged, and the student is told.
   A step is taken now and explained later.
3. Keep evidence: logs, the report itself, and a description of what was exposed (which tables, how many rows,
   from when to when), never a copy of student data. Do not delete anything to tidy. The retention limits
   the privacy page states still apply.

## The first day

1. Find what was reached: which tables, which students, which kinds of data (the privacy page's list of
   what Knowlu holds is the checklist). Portal passwords are never sent to us, so none can have been
   reached from our side; the record states that.
2. Decide breach or not, and write the time.
3. If it is a breach, work out the **shortest clock** for the students affected (next section) and write
   the deadline in the record.

## The clocks

- The promise to students: the shortest time the law where they live requires, never later than 45 days
  after we determine the breach. Notice says what happened, what was in it and what to do about it.
- Colorado, Florida and Washington require **30 days** (audit, citing the PRC 50-state survey, 2026 edition).
- Alabama's limit is **45 days**, with notice to the attorney general above 1,000 residents (audit, gap 7). The
  audit also names Alabama's reasonable-security duty (Ala. Code section 8-38-3). It wrote that when the business
  was assumed to be in Alabama, and since KNOWLU LLC is in Kentucky, the spec puts the security duty under
  Kentucky (spec section 8, item 7). Whether the Alabama duty reaches a Kentucky LLC holding Alabama residents'
  information is **[unverified]**.
- Some states say only "without unreasonable delay" (the privacy page). **[unverified]** which states, and
  what that means in days; until checked, treat it as the shortest clock and send notice as soon as the
  facts are in.
- Kentucky, where KNOWLU LLC is organized: its breach law (KRS 365.732), any Kentucky reasonable-security
  duty, and whether Kentucky's consumer data protection act reaches Knowlu are all **[unverified]**
  (spec section 8, item 7).
- Attorney-general notices: the only threshold the sources give is Alabama's (above 1,000 residents).
  Every other state's attorney-general notice, its threshold and its form are **[unverified]**. For each
  state with an affected student the record lists whether a notice is owed, with the source checked.
- If students in several states are affected, the earliest deadline governs all of them. This is stricter than the
  page, which promises each student the shortest clock for their own state.
- The audit sends breach clocks by state, and the Alabama § 8-38 programme, to the lawyer (audit section 6), and
  the spec sends the 45-day promise for everyone with them (spec section 8, item 7). Every figure in this
  section is the audit's reading until the lawyer has read it.

## What is recorded, and where

One written record per incident, started in the first hour and kept private, never in the public
repository: the reporter, the time reported, the time determined, the systems and data reached, the
students affected by state, every action with its time, each notice sent (to which group and how many, or to which attorney general;
when; from which address) and the lessons. How long a closed record is kept is not decided here. The storage place is [the business mailbox, Quinn's to
name] and its shared drive, once they exist. Until then, the record is a file outside the repository,
named by date.

No secret, token, password or student content goes into the record; it names the kind and the count.

## Who is told, and by which address

- **Students affected:** by email to the address on the account, from [the business mailbox, Quinn's
  to name], with what happened, what was in it and what to do about it, and the address a person
  reads for replies.
- **Attorneys general:** where a law asks (see the clocks), in the form that state asks for.
  **[unverified]** beyond Alabama.
- **Reporters of a way in:** answered by a person at security@, whether or not it was an incident.

## The three addresses and the mail rule

`support@`, `security@` and `hello@` (privacy page) move to one business mailbox, [the business mailbox,
Quinn's to name]. All three stay in use as published; they become aliases of it. Mail to security@ reaches the person responsible for security directly, as
the page promises, and does not wait on whoever reads support@ and hello@. If the new mailbox is not hosted
where the privacy page says (Cloudflare's routing, a mailbox Google hosts), the page changes first, in a
release, under the Contract workflow, and the move waits for that release to deploy. Until the mailbox
exists, the current forwarding stays, and the pilot's first student waits for it (the roadmap's owed list: a
business mailbox before the first pilot student).

**Rule for keeping mail.** The person who answers support@ and hello@ owns it:

1. deletes a waitlist address once its invite is sent, or its owner asks to come off the list;
2. uses waitlist addresses for nothing but the invite.

## Owed by Quinn

- Make the business mailbox and name it here in place of "[the business mailbox, Quinn's to name]".
- Move the three addresses onto it, once the privacy page names where its mail is kept.
- Say who the person responsible for security is, and who answers support@ and hello@, in the private
  record, not in this file.
- Take the **[unverified]** points to the lawyer (spec section 8, item 7).
