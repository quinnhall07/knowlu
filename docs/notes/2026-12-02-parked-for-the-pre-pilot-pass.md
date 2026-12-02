# Parked for the pre-pilot pass (2026-12-02)

**What this is.** The one list the pass before the pilot starts from. On 2026-12-02 Quinn parked the work on the terms,
the privacy page and wording:

Quinn, 2026-12-02: "In fact, going forward, can we just forget about terms of service, privacy policy, and specific wording? I just want to make the product how I want and make it well. Then, before the pilot, we can work out what needs to be updated."

Nothing below holds any other work (`HANDOFF.md` §1). Changed 2026-12-02: this paragraph named two exceptions, Draft A holding v0.4.3's T16 and the Mac seams (section 4) and Draft C holding v0.4.4's T9b, T9a's login panel and so that release (section 5); Quinn's answer (section 4) removed both, so no build task waits on either draft. For each item: what it is, where its document is, what Quinn
already answered (verbatim, by that document's own question numbers) and what is still open. Answers given before the
steer are kept here for the pass; where this note is their only record, it says so.

## 1. The privacy bump B2, with its terms half

**What.** The privacy page made true to the code, the two retention jobs (C3, C4), the Google wording, C21's console
facts (D16), and one terms version (D12). **Document:** `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md` (PR #103);
no plan. **Answered** (its §9; recorded only here, not yet in the spec):
1. The truth rule (D1).
   Quinn, 2026-12-02: "Yes, correct them now (Recommended)"
2. Releases for C30 and C31.
   Quinn, 2026-12-02: "Yes, before v0.5.0 (Recommended)"
3. A release for C33's mailbox id.
   Quinn, 2026-12-02: "Yes, before the first pilot (Recommended)"
4. The relay wording (D5).
   Quinn, 2026-12-02: "Precise now, short bump later (Recommended)"
5. The calibration clause (D6).
   Quinn, 2026-12-02: "Yes, leave those three out (Recommended)"
6. Syllabi (D11).
   Quinn, 2026-12-02: "Yes, with its own release (Recommended)"
7. Knowlu's own mail (D15).
   Quinn, 2026-12-02: "Not decided yet"
8. The terms half, gated by counts (a) and (b) (D12).
   Quinn, 2026-12-02: "Yes, gated by the two counts (Recommended)"
9. The footer "A desktop app for Windows and Mac".
   Quinn, 2026-12-02: "Leave it (Recommended)"
10. Does C1 ride v0.4.2's tag (D18)?
    Quinn, 2026-12-02: "C1 rides the tag (Recommended)"
11. Where the consent sweep keeps rows longer (D13).
    Quinn, 2026-12-02: "Accept both (Recommended)"
12. The 2026-11-21 changes (D18).
    Quinn, 2026-12-02: "Yes, that rule (Recommended)"
13. Migration 3 (D7).
    Quinn, 2026-12-02: "Take it (Recommended)"
14. The one terms email.
    Quinn, 2026-12-02: "One email, no date (Recommended)"

**Open.** Question 7, the mail host. The plan and its two reviews. C21 needs Quinn's dashboards. Questions 10 and 14
name v0.4.2, which no longer carries B2, so which release does is the pass's. `HANDOFF.md` §1's follow-up (a)
(`app/src/account.rs`'s 503 reading) was to ride B2's `account.rs` task; it now waits for the next `account.rs` Contract
task, v0.4.4's (the roadmap's constraint 4). Questions 2 and 3 gave C30 and C31 a release before v0.5.0, and C33's
mailbox id one before the first pilot student: roadmap placement owed for all three (C33 is code, so it cannot wait for
a pass held just before the pilot).

## 2. Terms re-acceptance, C1

**What.** The ask to accept a new terms version before going on. **Document:**
`docs/specs/2026-12-01-v042-terms-reacceptance-design.md`, on PR #105 (open; not on `main`); no plan. **Answered**
(its §5, in the order the spec asks them; recorded only here):
- Question 6. Accept takes the terms key from a server reply.
  Quinn, 2026-12-02: "Take the server check (Recommended)"
- Question 1. Is B2's terms version a material change?
  Quinn, 2026-12-02: "Yes, material (Recommended)"
- Question 2. Quinn accepts B2's terms in the app.
  Quinn, 2026-12-02: "In the app (Recommended)"
- Question 3. "Applies to you", and the notice.
  Quinn, 2026-12-02: "Accept all of it (Recommended)"
- Question 4. The words.
  Quinn, 2026-12-02: "Take them as written (Recommended)"
- Question 5. C1 carries B2's terms half if B2's count takes it out.
  Quinn, 2026-12-02: "Yes, C1 carries it (Recommended)"
- Question 7. N2 and N3.
  Quinn, 2026-12-02: "Keep both (Recommended)"
- Two more lines for the first key, line 4 "The 30-day money-back guarantee now covers only your account's first yearly
  charge; renewals are not covered." and line 5 "The terms now promise a full refund of a yearly charge made after you
  cancelled or deleted your account, or made twice for the same period, if you write within 30 days.".
  Quinn, 2026-12-02: "Take both lines (Recommended)"

**Open.** The fixes for question 6's option (a), N2 and N3 were applied as worded and have not been reviewed again.
The plan. Which release carries C1 (with B2, section 1).

**What the site environment's lane does now.** Its plan's `docs/reference/price-change.md` row
(`docs/plans/2026-12-02-site-environment-plan.md`, the documents table) adds the material-terms clause "only once Quinn
has taken C1's question 3". Quinn has (above), but the answer is recorded only here, not in C1's spec. So that row
leaves the clause out until the pass.

## 3. The money-back amendment's consequences

**What.** Signed (Quinn, 2026-12-02: "I sign the money-back amendment as worded"): the guarantee covers an account's
first yearly charge only. **Document:** `docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md` (PR #123,
merged). **Answered:** its seven questions, recorded under each in that draft. **Open:** its entry into the cloud
design and every consequence its §8 block names (the terms page, the catalog line, the homepage line, VISION, the
README check, and the guard, rejoin, B2 and C1 notes by their authors), with its §7 tasks. Its question 2 put it in
B2's terms version in v0.4.2; it now goes wherever B2's does. Until then the published terms stand.

## 4. Draft A, the Mac

**What.** Amendment 2026-11-21a, unsigned. **Document:** `docs/specs/2026-12-01-amendment-draft-a-mac.md`, on PR #113
(open; not on `main`). **Answered** (its "Questions that are Quinn's"; recorded only here):
- Question 1. When `VISION.md` and `CLAUDE.md` change.
  Quinn, 2026-12-02: "At v0.4.23 (Recommended)"
- Question 2. What a pilot student with only a Mac gets.
  Quinn, 2026-12-02: "Yes, no date yet (Recommended)"
- Question 4, for C1, C2 and C4 only (the oldest macOS, one universal build, the wire).
  Quinn, 2026-12-02: "Take all three (Recommended)"
- Question 5. The words in §2 marked "Quinn words this".
  Quinn, 2026-12-02: "Take them (Recommended)"

Also, v0.4.4's spec (`docs/specs/2026-12-01-sources-in-the-console-design.md`), §8 question 2, build the credential
interface before Draft A is signed:
Quinn, 2026-12-02: "Yes (Recommended)"

**Why it is here.** Parked by Quinn's answer, not by the controller's reading of the steer. Asked which holds for the
two unsigned amendment drafts, A (the Mac) and C (school sign-in):
Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass."
So no build task waits for Draft A to be signed: v0.4.3's T16 (the macOS job), the M-03 plan and the Mac seams of v0.4.4's D12
(v0.4.4's T10c) are built and merged on Quinn's rulings. The M-03 plan still needs its one review before it is built.

**Open.** Question 3 and C3 were not asked: C3's sentence has an open wording finding (the appendix, with its three
questions). The signature, in the pre-pilot pass. Changed 2026-12-02: v0.4.3's T16 and the Mac seams no longer wait on it
(above).

## 5. Draft C, the onboarding and the school sign-in

**What.** Not written. What it must record is the roadmap's drafts table, row C
(`docs/plans/2026-11-21-v04x-to-v050-roadmap.md`, section 5.6). **Answered,** in v0.4.4's spec §8, before the steer:
- Question 3. How Draft C words the password-field guard (D3.6).
  Quinn, 2026-12-02: "Yes, those words (Recommended)"
- Question 9. The signatures v0.4.4 waits on.
  Quinn, 2026-12-02: "Yes, write Draft C now (Recommended)"

**Why it is here.** Parked by Quinn's answer, not by the controller's reading of the steer. The question was put on
2026-12-02 (section 4 quotes the answer): "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass."
Changed 2026-12-02: this section said, before that answer, that v0.4.4's password-field guard (T9b, "Only after Draft C is
signed") waited for Draft C's signature, and T9a's login panel with it, so "Sign in again", "Add a source" and v0.4.4's
release waited for it (the spec's D12), and that the recommendation was to write Draft C now. What holds now: no build task
waits for Draft C's signature. v0.4.4's login panel (T9a, T9b step 2) and release are built and merged on Quinn's rulings,
and Draft C is written and signed in the pre-pilot pass, not now. (Question 9's answer above, "Yes, write Draft C now
(Recommended)", is kept as given; this later answer sets when.)

**Open.** Writing it, its two reviews, the signature, all in the pre-pilot pass. Changed 2026-12-02: v0.4.4's guard widening (T9b) no longer rests on it. Quinn's answer does not name v0.4.13, whose roadmap row still lists "draft C signed" among what it needs; that stays as written until Quinn rules on it.

## 6. The terms email, the account counts and the 14-day notice

**What.** B2's counts (a) and (b) and its one email (B2 D12, D18, §8's Order), and C1's notice rule (C1 D6). **Answered:**
B2 questions 8, 12 and 14 and C1 question 3 (sections 1 and 2). **Open:** all of it runs with the release that carries
the terms change.

## 7. The lawyer's list

**What.** The roadmap's packet (section 5.6, "Hire the lawyer"), plus what later documents added: B2's by-kind access
warning and D6's ten-account views (B2 §9's closing lines), C1 question 3's reading and its two cases, and the
money-back draft's questions 3 and 4. **Open:** hiring the lawyer and sending the packet.

## 8. Google's submission

**What.** The read-only Calendar permission, verified by Google (roadmap section 5.6; rulings 29, 39 and 50). It waits
for the privacy page with B2's Google wording (B2 D6) to be live. **Open:** which permission to ask for, the video and
the submission.

## 9. The site's FAQ deploy

**What.** C28's line (PR #109) is on `main` and not on knowlu.com. It rides the site environment's first run
(`docs/plans/2026-12-02-site-environment-plan.md`). **Open:** that run.

## Draft A, C3: the open wording finding

A read-only fact-check of Draft A's C3 sentence, 2026-12-02, from its "Gap 2" on, verbatim. One paragraph is left out,
marked where it stood.

**Gap 2, writers that put back, copy or move bytes unchanged.**
- **Sync's rollback** (`sync.rs:1296-1309`; `:1303` writes back the bytes taken by `fs::read` at `:1266`). It runs only inside `restore_all` (`:1400`), and only on a vault the wizard has just made: `restore_into` refuses any other (`:1545-1548`, `not_fresh` at `:1507-1532`). The bytes it puts back were written moments earlier on the same machine, by the scaffold through `write_text` (`app/src/scaffold.rs:727-730`) and by ledger appends. So the outcome matches C3's first sentence, though the rollback never picks an ending itself. It is not false in effect, but C3 does not describe it.
- **Restore from a backup folder** (`app/src/onboarding.rs:840-848`, `copy_tree` at `:918-925` using `std::fs::copy`). The backup folder holds every note folder plus `state/`, `config/` and `profile/` (`engine/src/backup.rs:20-25`). Restoring a Windows backup on a Mac makes a vault whose notes, config files and journal lines are all CRLF, created by Knowlu on a Mac. **This is where C3's first sentence is false.**
- **Moves keep their bytes.** `write::delete` and `move_note` rename (`engine/src/write.rs:602`, `:633`). So do sync's case-only rename (`sync.rs:1657-1667`) and a pulled delete, which goes through `write::delete` (`sync.rs:1133-1134`). In a mixed vault an archived note keeps the other system's ending.
- **The backup itself copies bytes as they are**, into the student's backup folder outside the vault: the mirror (`backup.rs:50-55`, `:82-83`) and the zip snapshot (`:135`).
- **Applying another desktop's write does take the local ending.** Field edits go through `write`, which reads with `read_text` and writes the whole file with `write_text` (`write.rs:161`, `:182`). New pulled notes use `sync.rs:2342-2351`. Seed replacements use `:1925`. Pulled journal records use `ledger.append` (`:1019`). On a Mac, `write_text` writes the text as given (`pystr.rs:91-92`). So a row from the account that held `\r\n` would stay CRLF. That is C4's known gap. Under today's code no desktop pushes such a row (C4, `sync.rs:724`, `:748`), so C3 needs no words for it.

**What a reader would get wrong with the words as they are:**
- They would expect a vault restored from a backup folder onto a Mac to be LF, when it is byte-for-byte CRLF.
- They would expect archiving or renaming a note to rewrite its endings.
- They would not know which ending `today.md`, `events.md`, `calendar.md` and `runner-log.md` carry.

*(Left out here: one paragraph on where the check was read, because it named a local folder. It said the commit the
check read could not be confirmed, and that it read Draft A's working tree.)*

| item | exists / partial / missing | evidence | size |
|---|---|---|---|
| C3 covers generated markdown under `state/` | missing (not mentioned; nothing false) | `cli.rs:674`, `:1256`; `eventroster.rs:243`; `calfeed.rs:912` | S, 1 file (the draft), contract-list no |
| C3 true for writers that copy, move or put back bytes | partial (false for the backup-folder restore; rollback true only because of `not_fresh`) | `onboarding.rs:840-848`, `:918-925`; `sync.rs:1303`, `:1545-1548`; `write.rs:602`, `:633`; `sync.rs:1657-1667` | S, 1 file, contract-list no |
| C3's evidence on JSON endings | partial (four files have no line ending, not "a bare `\n`") | `passes.rs:171`; `sync.rs:253`, `:337`, `:1496`; `mail/held.rs:76` | S, 1 file, not signed text, contract-list no |
| A Mac write of text that already holds `\r\n` | exists as C4's known gap; under C4 no row holds one | `pystr.rs:91-92`; `sync.rs:1089`, `:2342-2343` | none now |

**Proposed C3 sentence, in full:**

"Each note, config file, generated markdown file under `state/`, and journal or ledger line Knowlu writes takes the line ending of the system that writes it: CRLF on Windows, LF on a Mac. A one-line edit made in place keeps that line's own ending and every other byte, and a file Knowlu moves, copies or puts back keeps all of its bytes. Generated JSON under `state/` is written the same on both systems. The engine reads either, and the same text on either system is the same note."

**Questions for Quinn:**
1. Should the signed C3 be the sentence above? **Recommend: yes.** It adds two phrases, needs no code, and is true of every writer listed here.
2. Should restoring from a backup folder switch a file's line endings to the new system's? **Recommend: no, keep the byte-for-byte copy.** The engine reads either ending, the copy is what keeps a backup trustworthy, and changing it would mean new code in `app/src/onboarding.rs` for no reader that needs it.
3. Should C3's evidence list every generated JSON file and which ones end in `\n`? **Recommend: yes, at signing.** It is not signed text. Naming `passes.rs:171` and `sync.rs:253`, `:337`, `:1496` warns that adding a `"\n"` to any of them would make Windows and Mac bytes differ.
