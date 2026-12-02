FAIL

# Draft A (the Mac), review round 1

Verdict for the controller: PASS_WITH_FIXES. Two Important and eight Minor findings. Each one closes with the
wording given below, and none needs a redesign. Line 1 says FAIL because the two Important findings are in the
amendment block Quinn would sign. They have to be fixed before the draft goes to Quinn.

Reviewed: `docs/specs/2026-12-01-amendment-draft-a-mac.md` (r1, uncommitted) in the `draft-a` worktree at
`origin/main` `d550ea45`. Spec/plan mode, round 1 of 2. Nothing was edited.

## What was checked and holds

- **The rulings.** The ledger rows quoted in §1 match the private run ledger word for word. They are the 07:47 Mac
  line, ruling 9 at 08:05 item (3) and ruling 19 at 08:44 item (4). Quinn's words are kept apart from the
  controller's gloss. "Five minutes before review r1" is right: the ruling came at 08:44 and the review at 08:49.
  Roadmap 11.1 has no reading of either ruling (`roadmap:2445-2485`).
- **Signed text.** These sit at the lines cited: `VISION.md:119`, `:150-152`, `:156-157` and `:158`. The vault
  line has moved to 158, as S2 says. So do the cloud design's `:30`, `:89-103`, `:100`, `:440-442`, `:444`,
  `:554-555`, `:681-683`, `:798` and `:1234`, and `CLAUDE.md:3`, `:103-107`, `:166-167`, `:170` and `:173-175`.
  The amendment's heading, its date and its UNSIGNED status follow the cloud design's form. Amendments are dated
  by ruling day: 2026-11-10 was signed 11-11, and 2026-11-17 was signed 11-20.
- **Code.** Each cite was opened at `d550ea45`:
  - `pystr.rs:20`, `:22-28`, `:84-98`.
  - `write.rs:161`, `:182`.
  - `ledger.rs:38-46`.
  - `sync.rs:677`, `:724`, `:746-748`, `:1089-1095`, `:1121-1127`, `:1549-1560`, `:2342-2346`.
  - `onboarding.rs:549`, `state.rs:284-288`.
  - `grades.rs:296`, `:584`, `:628`; `mail.rs:558`; `mail_session.rs:333`.
  - `tauri.conf.json:5`; `size-gate.ps1:1-8`, `:16-17`; `release.yml:200`.
  - `Cargo.lock`'s three pins.
  - In the registry sources: `webview_window.rs:1129-1140`, `app.rs:452-455`, `wkwebview/mod.rs:221-243` and
    `tauri-utils config.rs:633`, `:691-692`.

  C1's claim is confirmed. Below macOS 14, wry quietly falls back to `defaultDataStore`. C3's claim holds too: the
  scaffold also writes through `pystr::write_text` (`app/src/scaffold.rs:727-730`), so no code is needed.
- **The site.** The facts in §2 are right: `terms.html:16` is the og:title tag, `:48` is version 2026-11-21, `:52`
  says "desktop app", `:109` says "start with Windows" and `:148` is the footer. The privacy footer is `:244`, the
  homepage lines are listed, and `joined.html:59` still says Windows. The draft answers the brief's question
  plainly: the agreement's own text names no Mac, but the page footers run ahead of the signed text.
- **Agents.** `contract-engineer` and `contract-reviewer` are named at Opus 5.5, xhigh, as `CLAUDE.md`'s table
  gives them. No other agent is named. Size is Contract, which is right because C3 is a rule about vault bytes.
- **Rule 1 and rule 2.** There is no single-user assumption: the draft speaks of a borrowed Mac and the student's
  home folder. No frozen reference is touched (U5). Both questions for Quinn carry a recommendation, and signed
  text answers neither.

## Important

**I1. §6, the amendment's (1): "now reads" drops the rest of ruling 1.**
- **The problem.** "(1) Ruling 1 of 2026-09-17, as reaffirmed on 2026-09-29, now reads: Knowlu is a desktop app
  for Windows and macOS (ruling 19)." Ruling 1 (cloud design `:444-446`) and its reaffirmation (`:554-555`) also
  say there is no web app and no mobile app, and nothing builds toward either. Ruling 19's sentence, as the
  ledger's 08:44 row and `roadmap:102-103` record it, keeps that clause: "... OS-native webview. No web app and
  no mobile app, and nothing builds toward either."
- **What goes wrong.** Under "now reads", the newest signed text says only "a desktop app for Windows and macOS".
  A later spec could argue that Amendment 2026-11-21a replaced ruling 1 whole, which would reopen the parity
  question that 2026-09-17 closed. The S4 and S5 markers would point at a sentence with no "no web, no mobile" in
  it. The draft says it changes "as few words as ruling 19 requires", and this block changes more.
- **Fix.** Replace (1) with: "(1) In ruling 1 of 2026-09-17, as reaffirmed on 2026-09-29 (1), the words 'a
  Windows desktop app' become 'a desktop app for Windows and macOS' (ruling 19). The rest stands unchanged: no
  web app and no mobile app, and nothing building toward either; a phone still takes its own signed amendment."

**I2. §6: the block Quinn signs has no operative text for (3) to (6), and it points at a question.**
- **The problem.** The block says "(3) to (6): C1 to C4's sentences, as Quinn words them" and "S1 to S3, S8 and
  S9 change when Question 1 below says". When the block joins the cloud design after Amendment 2026-11-17, its
  rules about vault bytes (C3) and the wire (C4) would exist only as a pointer into a draft file. That file has
  revisions (r1, r2), so the signed words would depend on which revision was meant. "Question 1 below" does not
  exist in the cloud design at all. Every signed amendment so far carries its own rulings (2026-09-17 `:444ff`;
  2026-11-17 quotes its R and U rows). Draft D has the same pattern, but that is no defence.
- **What goes wrong.** v0.4.3's M-03 contract plan and v0.4.23's M-09 test would argue from a rule whose exact
  words are not in the authority. A later edit to the draft would silently change what was "signed".
- **Fix.**
  - Write C1 to C4's four bold sentences into the block in full, as (3) to (6). Mark them "Quinn words this" until
    signing.
  - Replace "when Question 1 below says" with the answer Quinn gives, written into the block at signing. If the
    roadmap is kept, the answer reads: "S1 to S3 in the signing commit; S8 and S9 in the PR that makes each stale."
  - Name the draft by path in the Authority line.
  - Fill the review slot with this report's real path, `docs/reports/2026-12-01-draft-a-review.md`, and the
    round 2 path, not `____-r1.md`.

## Minor

**M1. §3 U5: four of the eight Python references are not CRLF.**
- **The problem.** "The eight written by Python and the three read-model ones stay CRLF" is wrong for four files.
  `git ls-files --eol` shows `i/none` (no line ending at all) for `zybooks-parsed-reference.json`,
  `vhl-parsed-reference.json`, `run-records-reference.json` and `pyyaml-safe-dump-reference.json`.
- **What goes wrong.** A v0.4.3 implementer reading U5 might "fix" what looks like a missing CRLF.
- **Fix.** "keep their bytes exactly (CRLF, or no line ending at all for the four parsed or emitted JSON
  references)".

**M2. §4 C3's sentence describes whole vaults, but the engine works file by file.**
- **The problem.** "A vault made on Windows uses CRLF" stops being true once the vault is edited on another
  system. Each rewritten note becomes that system's ending, because `read_text` normalises and `write_text` uses
  the local `NEWLINE` (`pystr.rs:84-98`). A journal day file appended to on a Mac gets LF lines after its CRLF
  ones (`ledger.rs:38-46`). Also, on a Mac `write_text` does not normalise (`pystr.rs:89-90`), so it writes text
  that already contains `\r\n` as given.
- **What goes wrong.** A vault folder a student copies to a Mac by hand becomes mixed. The engine reads it fine,
  but the signed sentence says it cannot happen.
- **Fix.** "Each file is written with the line ending of the system that writes it: CRLF on Windows, LF on a
  Mac. The engine reads either, and the same text on either system is the same note."

**M3. §4 C4's sentence is broader than its evidence.**
- **The problem.** "Nothing Knowlu sends to the account carries a system's line ending" is shown only for sync.
  Issue reports carry raw log lines (`app/src/report.rs:207`, `:219`), and coursework transport sends portal
  replies. The draft also makes "any change that would send a raw line ending" a contract change. The evidence
  also leaves out what keeps journal records equal across systems: `set_body` records carry the `sha256` and
  `bytes` of the normalised body (`engine/src/write.rs:723-726`, `:746-752`).
- **What goes wrong.** An issue-report change becomes a contract change by accident. Or the one hash that
  matters, the journal's, is not named in the rule that protects it.
- **Fix.** "Nothing sync sends to the account carries a system's line ending: note bodies, journal records and
  the digests inside them are over `\n` text. Each desktop writes its own ending when it saves what it pulled."
  Cite `write.rs:723-726` and `:746` beside `sync.rs:746`.

**M4. §2, "The site today": the `unverified` can be settled.**
- **The problem.** The draft cannot say who changed the terms' "Windows app" to "desktop app".
- **What was found.** Both "desktop app and a service" and the footer "for Windows and Mac" on `terms.html` came
  in `9f593aa2` (PR #90, 2026-11-21). The change is recorded in
  `docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md:50` ("the terms say 'a desktop app'"). That
  file is the legal amendment of 2026-11-21, applied over the approved text at
  `2026-11-17-legal-pages-rewrite.md:588`.
- **Fix.** Replace the `unverified` sentence with that citation.

**M5. §5, "It does not unlock": the privacy page's Windows lines are listed only in part.**
- **The problem.** The draft lists `:60`, `:65` and `:106`. The page also names Windows, Credential Manager or
  DPAPI at `:66` (kept sign-ins: "Windows encrypts its sign-in cookies"), `:80` (the name Windows gives the
  computer), `:84`, `:217` and `:227`.
- **What goes wrong.** B6 at v0.4.23 works from this list and leaves Windows-only sentences on a page that Mac
  students accept.
- **Fix.** List all eight lines, or write: "every line of `site/privacy.html` that names Windows, Credential
  Manager or DPAPI (eight today: `:60`, `:65`, `:66`, `:80`, `:84`, `:106`, `:217`, `:227`)".

**M6. §3 U6 leaves out the second kept session.**
- **The problem.** The cloud design's Amendment 2026-09-30 (2) also describes Windows only: "a saved mail
  sign-in, one WebView2 profile per connected mailbox ... its cookies DPAPI-encrypted" (`:750-752`).
- **What goes wrong.** v0.4.23 settles what protects the Blackboard session on a Mac and leaves the mail sign-in
  unsettled.
- **Fix.** Add `:750-752` to U6. Both kept sessions need their Mac protection written before any Mac build keeps
  one, and each gets a marker if the answer differs from Windows.

**M7. §5, the v0.4.3 rider: who writes the plan.**
- **The problem.** "`contract-engineer` writes it [the one-page Contract plan]". Roadmap `:1238-1239` gives
  `contract-engineer` M-03's test, not the plan. `CLAUDE.md`'s table gives plans to `planner`, which runs on Opus
  5.5 at xhigh under the 2026-12-01 ruling.
- **Fix.** "`planner` (Opus 5.5, xhigh) writes the one-page plan, `contract-engineer` (Opus 5.5, xhigh) writes the
  test, and `contract-reviewer` (Opus 5.5, xhigh) reviews the diff."

**M8. Questions 1 and 2: each recommendation needs one more sentence.**
- **Question 1.** The case for changing `VISION.md` in the signing commit rests on "Check every design against
  this file" (`VISION.md:3`). It leaves out the next sentence, that VISION "states what holds now" (`:4`): from
  signing until v0.4.23 the app is Windows-only (`HANDOFF.md:147-154`). It also leaves out that a signed cloud
  design amendment already wins over older text (`CLAUDE.md`, "Read first"). The draft's own precedent, the price
  amendment changing VISION when the price became true (`:1509-1512`), points toward the roadmap's timing.
  **Fix:** add a sentence saying why `:4` does not hold meanwhile, or change the recommendation to the roadmap's
  timing.
- **Question 2.** "Tell a Mac-only applicant that the Mac build comes later in the term" promises a date the
  roadmap does not give: no fixed date (ruling 14), with v0.4.23 the 23rd release of 24.
  **Fix:** "tell a Mac-only applicant the Mac build is not ready and give no date until the pace check
  (ruling 47)".
- **Length.** The brief asked for one page, and the draft is about four. Cut the excess from §2's site paragraphs
  and the U list's restated evidence, not from the decisions.

## Not found

There is no change to a contract-list file (docs only). PRIVACY_VERSION and the `generate_handler!` lists are
untouched, no frozen reference is touched, and no private detail appears beyond what the roadmap already
publishes.
