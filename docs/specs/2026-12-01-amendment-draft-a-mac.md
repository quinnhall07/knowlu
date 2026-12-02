# Amendment draft A: the Mac (r2, 2026-12-01, UNSIGNED)

**Review status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-draft-a-review.md`. Re-review:
`docs/reports/2026-12-01-draft-a-review-r2.md`, verdict FAIL (one Important finding, N1); open items applied as
worded after the re-review; not reviewed again.

**Status.** A draft for Quinn's signature. The wording is Quinn's. Until Quinn signs, the signed text stands and the
app is Windows-only (`HANDOFF.md:147-154`). This draft edits no signed file; it only lists the sentences that change.
**Size:** Contract (a new release target, and C3 is a rule about vault bytes). **Waiting on it:** v0.4.3's Mac riders
M-03 and M-04, v0.4.4's portable seams, the Mac spike and v0.4.23. The plan is the roadmap's
(`docs/plans/2026-11-21-v04x-to-v050-roadmap.md`, "roadmap": `:552-554`, `:608`, `:1054`, `:1134`, `:1244`, `:2270`).
Code is cited at `origin/main` `d550ea45`. Crate sources are cited at the versions `Cargo.lock` pins: `tauri` 2.11.5
(`:4197-4198`), `tauri-utils` 2.9.3 (`:4470-4471`), `wry` 0.55.1 (`:6001-6002`). Review r1 is
`docs/reports/2026-12-01-draft-a-review.md`; "Review r1: what was done" says what r2 did with each finding, and
"Re-review: what was done" says what followed the re-review. The last section lists what is Quinn's to decide.

## 1. The rulings (Quinn, 2026-11-21)

These are copied from the roadmap session's run ledger, a private file (`.superpowers/sdd/2026-11-21-v04x-roadmap/progress.md`),
by row time (UTC) and round. The numbers are the roadmap's (`:54-56`, `:77`, `:102-104`).

| # | Row | Quinn's words | The controller's record (not Quinn's words) |
|---|---|---|---|
| — | 07:47, mid-turn | "We'll also need to get it working on Mac." | "v0.5.0 scope gains the twelve "Coming" sites (site/index.html:91-102) and macOS" |
| 9 | 08:05, round 2, item (3); asked at 08:00 as "the Apple account" | "Yes, as the company (Recommended)" | None in the row. The roadmap reads it as the company's Apple Developer enrollment (`:1061-1073`, `:1112`) |
| 19 | 08:44, round 4, item (4) (plan Q3) | "Sign as drafted (Recommended)" | "= "A desktop app for Windows and macOS, Rust + Tauri, OS-native webview. No web app and no mobile app, and nothing builds toward either."", and "the amendments still need Quinn's signature line in a docs PR" |

"As drafted" means draft r1's Q3. Quinn ruled on it five minutes before review r1 came back. That review asked for
three things: only the first words of `VISION.md:150` should change, the oldest supported macOS should be recommended,
and the size gate should be raised in the universal build's commit
(`docs/reports/2026-11-21-v04x-roadmap-plan-review-r1.md:368-371`). So ruling 19 settles S1's words, and it keeps
"No web app and no mobile app". C1 to C4 are not ruled; this draft recommends each one for signature. Roadmap 11.1
has no reading of either ruling.

## 2. The sentences that change

Each row changes only the words about the platform. S1's words are ruling 19's. Rows marked **Quinn words this** are
proposals. The cloud design's body is never rewritten: a sentence an amendment replaces gets a marker that points to
the amendment (`docs/specs/2026-09-09-knowlu-cloud-design.md:440-442`, "the cloud design").

| | As signed (file:line) | Proposed |
|---|---|---|
| S1 | `VISION.md:150`: "**A Windows desktop app**, Rust + Tauri, OS-native webview." | "**A desktop app for Windows and macOS**, Rust + Tauri, OS-native webview." The rest of the bullet stays (`:150-152`), including the phone clause and the size budget. It gains VISION's usual marker (`:156-157`): "*(amended <date>, the cloud design's Amendment 2026-11-21a, signed by Quinn)*" |
| S2 | `VISION.md:158` (5.6 cites `:157`; the line has moved down one since the roadmap's commit): "**Onboarding creates the vault** under `%USERPROFILE%\Knowlu\` and asks for sign-ins;" | **Quinn words this:** "**Onboarding creates the vault** in a `Knowlu` folder in the student's home folder (`%USERPROFILE%\Knowlu\` on Windows, `~/Knowlu/` on a Mac) and asks for sign-ins;". *Why `~/Knowlu`:* the cloud design's reason for the Windows folder holds on a Mac too: the folder is visible, and it sits outside the folders a cloud service syncs (`:100`). iCloud can sync a Mac's Desktop and Documents folders, but not the home folder |
| S3 | `VISION.md:119`: "(Windows' own dictation first; our own speech-to-text only if that proves too clumsy)" | **Quinn words this:** "(the system's own dictation first, on Windows or macOS; our own speech-to-text only if that proves too clumsy)" |
| S4 | The cloud design `:444`, ruling 1 of 2026-09-17: "Knowlu is a Windows desktop app, and that is the product." | The words stay. A marker goes after the sentence: "*(amended 2026-11-21: a desktop app for Windows and macOS; see Amendment 2026-11-21a at the end)*" |
| S5 | `:554`, Amendment 2026-09-29 (1): "Windows desktop, no web or mobile app, nothing building toward either." | The same marker |
| S6 | `:30`, §2: "Knowlu is a $9.99/month Windows desktop app with an account." | The same marker |
| S7 | `:39-54`, §3's diagram ("student's PC", `knowlu.exe`, `knowlu-engine.exe`, and the three Windows folders at `:52-54`), and `:91-103`, §4.1 (decided, D9): its tree names `%USERPROFILE%\Knowlu\` and `%LOCALAPPDATA%\knowlu\`, and it says "Two Windows users on one PC get two `%USERPROFILE%`s". 5.6's row leaves both out | **Quinn words this:** a marker after §3's diagram and after §4.1's tree: "*(amended 2026-11-21: on a Mac the vault is `~/Knowlu/`, and app data goes in the Mac's own application-data folder, which v0.4.4's spec names; see Amendment 2026-11-21a at the end)*". Today, on a Mac, onboarding refuses to start without `USERPROFILE` (`app/src/onboarding.rs:548-549`). With no `LOCALAPPDATA`, app data quietly falls back to the temp folder (`app/src/state.rs:285-288`, `app/src/main.rs:129`), and staging an update refuses (`app/src/commands.rs:702-706`). One read of `LOCALAPPDATA` sits outside `state::app_data_root()`: the flat-layout fold at `app/src/main.rs:124`. v0.4.4's app-data seam (M-07) has to reach it too |
| S8 | `CLAUDE.md:3`: "Rust + Tauri, Windows, desktop-only." | **Quinn words this:** "Rust + Tauri, Windows and macOS, desktop-only." |
| S9 | `CLAUDE.md:103-108`, the credentials paragraph: "in Credential Manager" and "App data lives under `%LOCALAPPDATA%\knowlu\`". `:170`: "the real Credential Manager". `:173-175`: "CRLF because vaults are" and "The engine translates CRLF on every vault read and write (`pystr`)." | **Quinn words this:** "in the system's credential store (Credential Manager; the Keychain on a Mac)", with the Mac's app-data folder beside Windows'; "the real credential store"; "CRLF because Windows vaults are" and "The engine reads either ending and writes its own system's (`pystr`)". All at v0.4.23. The roadmap's table puts the first paragraph and the credentials paragraph there (`:2434`). It does not list `:170` or `:173-175`; this draft adds them at the same release, which brings the Keychain tests (M-22) and the first Mac vault (M-09) (`:1906-1907`) |
| S10 | The cloud design's body on the credential store and CI: `:67`, "credentials must not leave Credential Manager (D11, §9)"; `:499`, "The device substitutes from Credential Manager"; §5.6 `:184-185`, CI "on `windows-latest`", "Trusted Signing via `signtool`", "the NSIS installer". 5.6's row leaves these out | **Quinn words this:** a marker after each. At `:67` and `:499`: "*(amended 2026-11-21: on a Mac, the system's own credential store, VISION's "OS keychain"; see Amendment 2026-11-21a)*". At `:184-185`: "*(amended 2026-11-21: a macOS job joins CI, and a Mac release is signed and notarized under the company's Apple enrollment, on GitHub's runners; see Amendment 2026-11-21a (2))*" |

Left out on purpose: lines about tooling, such as `CLAUDE.md:159-163`'s CI gate, which change with the job that
changes them (M-25). `README.md:8` ("Windows, Rust + Tauri.") is public but not signed text; it changes with
v0.4.23's docs (M-25, roadmap `:1910`), when a student can install the Mac build.

**The site today (this draft changes none of it).** The agreement's own text names no Mac: "Knowlu is a desktop app
and a service behind it" (`site/terms.html:52`), and one clause names Windows (`:109`). The pages around it run ahead
of the signed text. The footers of the terms (`:148`) and the privacy page (`site/privacy.html:244`), and the homepage
(`site/index.html:7`, `:18`, `:90-91`, `:414`, `:443`, `:448`, `:458`), say "Windows and Mac", Quinn's choice for the
pilot page on 2026-11-19 (`HANDOFF.md:163-164`). `site/joined.html:59` still says "A Windows desktop app." The terms'
"Windows app" became "desktop app" in commit `9f593aa2` (PR #90, 2026-11-21), as the legal amendment records ("the
terms say "a desktop app"", `docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md:50`); the roadmap's `:16`
was right when it was written. The Mac wording for both legal pages is M-02's, and B6 publishes it at v0.4.23
(roadmap `:688`, `:2084`).

## 3. Unchanged, and said so

- **U1.** `VISION.md:151-152` stays: the phone clause, "The account carries a student between desktops", and the
  50 MB budget. v0.4.23's proof restores a vault made on Windows onto a Mac (roadmap `:1919-1921`).
- **U2.** `VISION.md:185-187` stays: credentials live in "the OS keychain" and never leave the machine. The Keychain
  fits those words.
- **U3.** `VISION.md:30-33` stays: every desktop holds a plain-text mirror.
- **U4.** The release rules stay: CI-only, on GitHub's runners, signing secrets only in GitHub, `com.knowlu.desktop` on
  both systems (the cloud design's D1, `:13`; `CLAUDE.md:109-113`; `app/tauri.conf.json:5`). A Mac release adds a
  second signing chain (ruling 9); §5.6's text gets S10's marker.
- **U5.** The frozen references keep their bytes exactly and are never re-encoded (`CLAUDE.md:11-18`, `:173-175`).
  The four markdown references are CRLF, each read-model reference holds one CRLF, and the four parsed or emitted
  JSON references (`zybooks-parsed-`, `vhl-parsed-`, `run-records-`, `pyyaml-safe-dump-reference.json`) have no line
  ending at all. v0.4.3's tests deal with line endings inside the test, never in the file (roadmap `:1055`).
- **U6.** Two kept sessions are described for Windows only: ruling 12's Blackboard session ("one persisted WebView2
  profile", "Windows encrypts it for the Windows account (DPAPI)", the cloud design `:681-683`), and Amendment
  2026-09-30 (2)'s saved mail sign-in ("one WebView2 profile per connected mailbox ... its cookies DPAPI-encrypted",
  `:750-752`). On a Mac each is a WebKit store (C1). v0.4.23's spec and bump B6 must say what protects each one
  before any Mac build keeps it (roadmap `:688`, `:1908`), and each gets a marker then if the answer differs from
  Windows. The relay's DPAPI session store (`docs/specs/2026-09-17-c5-relay-fetch-design.md:52`) is already held to
  the portable rule by the roadmap (`:1077-1080`).
- **U7.** `tauri` never enters the engine, and TLS is `rustls`/`ring`, never OpenSSL (`CLAUDE.md:166-167`).
- **U8.** Nothing in draft D changes. Its `archived` and `term:` are written with the local line ending (C3) and sync
  as the same text (C4).

## 4. The choices recorded with it

The sentences in bold quotes are the ones Quinn signs (**Quinn words this**). §6 carries them in full.

**C1. The oldest supported macOS is 14 (Sonoma, 2023).** **"Knowlu runs on macOS 14 or later. The Mac build declares
14.0 as its minimum, so an older Mac will not open it."** *Why:* a kept sign-in (grades, mail) needs a web store of its
own, one that "forget" can delete. On Windows that store is a folder (`app/src/grades.rs:584`, `:628`;
`app/src/mail.rs:558`), deleted at `app/src/grades.rs:296` and `app/src/mail_session.rs:333`. WebKit has no such
folder. Its replacement is a store chosen by identifier, documented as "Available on macOS >= 14"
(`tauri-2.11.5/src/webview/webview_window.rs:1129-1140`), and deleted with `remove_data_store`
(`tauri-2.11.5/src/app.rs:452-455`). Below 14, wry does not fail. It quietly hands the window the shared default store
instead (`wry-0.55.1/src/wkwebview/mod.rs:221-243`). Every kept sign-in would then share the main window's cookies, and
"forget" could not remove any one of them. Tauri's own default minimum is 10.13
(`tauri-utils-2.9.3/src/config.rs:633`, `:691-692`), so 14.0 has to be set in the bundle (M-15). This confirms the
inventory's claim (M-10) at the pinned versions. Roadmap 5.4 only lists the question for the spike (`:1057`), and
whether WebKit's stores behave on a real Mac, with real cookies and a school's sign-on, is still the spike's to answer.
*Cost:* Macs too old for 14 are left out. Which Macs those are is on Apple's list, `unverified` here.
**Recommend: sign.**

**C2. One universal build.** **"The Mac build is one universal download, for Apple silicon and Intel Macs alike. The
size gate gets its Mac ceilings in the same commit that adds that build, and the commit message says why."** *Why:* a
student may not know which chip their Mac has. A web page cannot reliably tell either, because Safari reports an Intel
Mac on both kinds, so two downloads invite the wrong one. One build also means one signing and notarizing run and one
file for both kinds of Mac to update from (M-17's plan confirms the updater's entries). *Cost:* each binary roughly
doubles in size (the inventory's estimate, `unverified` until the first build). Today's gate holds the engine to 6 MiB
and the installer to 15 MiB. It runs only on the release runner and checks Windows files
(`scripts/ci/size-gate.ps1:1-8`, `:16-17`; `.github/workflows/release.yml:200`). Raising a ceiling is "a code change
here, in a commit that says why" (`size-gate.ps1:7-8`). The Windows ceilings do not move. `VISION.md:151`'s 50 MB
stays the limit for both systems. Whether a universal download also stays "ideally under 20" is known only once it is
built. **Recommend: sign.**

**C3. Notes, config and journal lines take the line ending of the system that wrote them; generated state JSON is the
same on both.** **"Each note, config file and journal or ledger line Knowlu writes takes the line ending of the system
that writes it: CRLF on Windows, LF on a Mac. A one-line edit made in place keeps that line's own ending and every
other byte. Generated JSON under `state/` is written the same on both systems. The engine reads either, and the same
text on either system is the same note."** *Why:* this is what the engine already does, so it needs no code.
The line ending is `"\r\n"` on Windows and `"\n"` elsewhere (`engine/src/pystr.rs:20`). Every read turns either one into `\n`
(`:22-28`, `:84-86`). Every note write and every journal line uses the local ending (`engine/src/write.rs:161`,
`:182`; `pystr.rs:88-98`; `engine/src/ledger.rs:38-46`, which notes that the cloud sandbox's journal already holds
LF), and vault creation writes through the same function (`app/src/scaffold.rs:727-730`). Generated JSON under
`state/` is written whole as JSON and a bare `\n` on every system: `state/grades.json` (`engine/src/grades.rs:584`),
and `state/calendar-series.json` and `state/plan.json` through `write_state_file` (`engine/src/commitments.rs:2230-2234`,
their bytes built at `:2029` and `:5382`). The journal and the run records sit under `state/` too, but as ledger
lines (`engine/src/runs.rs:100-107`), so the first sentence covers them. The rule is per file, not
per vault: a vault copied to a Mac by hand becomes mixed, because a rewritten note takes the writer's ending and a
journal day file appended on a Mac gains LF lines after its CRLF ones. The engine reads that vault the same. On a Mac
`write_text` writes its text as given (`pystr.rs:91-92`); that text is already `\n` text, because it comes from
`read_text` or from the account (C4). Forcing CRLF on a Mac would mean changing `pystr.rs`, which is on the contract
list, and no reader needs it. v0.4.23 adds a round-trip test (M-09, roadmap `:1907`). *Whole and in place:* a note
write is one-line surgery on the text, but the file is written whole: it is read through `read_text` and written back
through `write_text` (`engine/src/ingest.rs:118-125`, which `write.rs:22` imports), so a note is under the first
sentence. So is v0.4.4's Add a source, which writes `config/ingest.yaml` through `write_text` (its spec,
`docs/specs/2026-12-01-sources-in-the-console-design.md`, D4.2). "In place" is an edit that rewrites one line of the
file's raw bytes and leaves the rest. The one this draft has read is v0.4.3's update-times line in
`config/runners.yaml` (F-23; `docs/specs/2026-12-01-v043-shown-design.md`, D6), which keeps a CRLF file CRLF on a
Mac. Whether any writer today already edits a vault file that way is `unverified`. **Recommend: sign.**

**C4. What sync sends carries no system's line ending.** **"Nothing sync sends to the account carries a system's line
ending: note bodies, journal records and the digests inside them are over `\n` text. Each desktop writes its own
ending when it saves what it pulled."** *Why:* this is how sync works today. A note goes up as text read through
`read_text` (`engine/src/sync.rs:724`, `:748`). A journal record goes up as canonical JSON with no line ending at all
(`:677`), and a `set_body` record carries the digest and byte count of the normalised body, never its bytes on disk
(`engine/src/write.rs:723-726`, `:746-752`). A pulled note is written with the local ending (`sync.rs:2342-2346`), and
a restored one goes through `write_text` (`:1089`). The hashes sync compares are over that text (`:746`,
`:1094-1095`). The one hash of raw bytes, the wizard-seed record, is made and checked only on the desktop that did the
restore (`:1549-1560`, `:1124-1127`). *Scope:* the rule is about sync only. Issue reports carry raw log lines
(`app/src/report.rs:201-216`) and coursework transport carries portal replies; neither is under it. *The device:* each
journal record also names its computer (`engine/src/journal.rs:288`), which already differs between any two
computers. On a Mac the name comes from `KNOWLU_DEVICE`, `COMPUTERNAME` or `HOSTNAME`, else "unknown"
(`journal.rs:74-82`); whether a Mac app sees `HOSTNAME` is `unverified` until the spike settles it (M-08, roadmap
`:1057`, `:1907`). *Known gap:* the rule is held by the push side alone. Nothing on the server refuses a carriage
return (no `\r` in `cloud/supabase/functions/_shared/sync_rows.ts`), and on a Mac a pulled row is written as it came
(`sync.rs:1089` through `pystr.rs:91-92`; `sync.rs:2342-2343`). A row holding `\r\n` would leave CRLF bytes in that
one Mac file, but the note reads the same and its sync hash is taken over the read-back text (`sync.rs:1094-1095`), so
nothing breaks. **Recommend: sign, with no code for the gap now.** M-09's round-trip test (v0.4.23) adds that case.
If it ever shows harm, the fix is for `pystr::write_text` to normalise on every system, a one-line contract-list
change for `contract-engineer`.

## 5. What the signature unlocks, and what it does not

**It unlocks these, in order** (roadmap `:1052-1059`):
- **v0.4.3's riders, which no student sees.** The engine's tests pass on a `macos-latest` job that is not required yet
  (M-03, M-04; `:1235`). One of the three byte-compare tests is a sync test, so the riders get a one-page Contract
  plan (`:1239`). `planner` (Opus 5.5, xhigh) writes the plan, `contract-engineer` (Opus 5.5, xhigh) writes the test
  (`:1240`), and `contract-reviewer` (Opus 5.5, xhigh) reviews the diff (`CLAUDE.md`'s table; the 2026-12-01 ruling
  for `planner`).
- **v0.4.4's portable seams** (`:1257-1260`):
  - credentials behind one interface, with a stub off Windows (v0.4.4 builds the Windows half and its stub either
    way if Quinn answers its Q2 yes: `docs/specs/2026-12-01-sources-in-the-console-design.md`, D12 and §8 Q2);
  - the Windows-only calls gated;
  - the app-data path with a Mac branch, which also reaches the direct read at `app/src/main.rs:124` (S7);
  - the engine found by its platform's file name;
  - a new vault's config that no longer names Windows' store;
  - the Mac job made required.

  From then on, the portable rule applies to every new window, credential and path (`:1075-1080`).
- **The rest.** The webview half of the spike, on a borrowed Mac, which is not a release (`:1057`). Then v0.4.23,
  Knowlu on a Mac (`:1899-1924`).

**Contract-list files on the way** (`CLAUDE.md:136-138`). `app/src/credentials.rs` and `engine/src/wincred.rs` are
whole-file `cfg(windows)` (`credentials.rs:7`, `app/src/lib.rs:6`; `wincred.rs:43`). The device name lives in
`engine/src/journal.rs:74-82` and goes into every record (`:288`). The updater's restart is `app/src/updates.rs`
(M-18). So v0.4.4's credential seam and v0.4.23's lanes are Contract (roadmap `:1262`, `:628`, `:1906-1909`), and
`contract-engineer` (Opus 5.5, xhigh) makes those changes.

**It does not unlock:**
- **A Mac build any student can install before v0.4.23.** Every release is whole, and nothing is shown as coming
  (`:512-514`). Until v0.4.23 the app is Windows-only.
- **Apple's enrollment.** That is Quinn's act, starting with the D-U-N-S number (`:1112`). The spike's Keychain half
  and v0.4.23 both wait on it.
- **The Mac wording on the legal pages** (M-02): every line of `site/privacy.html` that names Windows, Credential
  Manager, DPAPI or a PC (eight today: `:60`, `:65`, `:66`, `:80`, `:84`, `:106`, `:217`, `:227`), and
  `site/terms.html:109`. Two are pinned word for word by `engine/tests/site.rs` (`:225` pins `:80`, and `:385-387`
  pins `:227`), and the legal amendment left `:66`'s platform words to the Mac lane
  (`docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md:99-100`). That comes with B6, at v0.4.23 (`:688`).
- **A kept sign-in on a Mac**, Blackboard or mail, until what protects it is written down (U6).
- **The automatic mail set-up on a Mac**, if the spike cannot prove it works (Q29, `:2232-2234`).
- **Anything for a phone.** A phone still takes its own amendment (`VISION.md:151`).

## 6. Signature

At signing, this joins the cloud design after the last amendment signed before it, which today is Amendment 2026-11-17
(`:1234`). Its letter follows the same pattern as draft D's `2026-11-21d` and the cloud design's Amendment 2026-10-16b
(`:798`). The controller settles the order with drafts B to E. Every line the block needs is written into it, so the
signed words never depend on a revision of this draft.

> ## Amendment 2026-11-21a — the Mac: a desktop app for Windows and macOS, macOS 14 or later, one universal build, each system's own line endings, a newline-neutral wire (Quinn's rulings of 2026-11-21) — **UNSIGNED**
>
> Authority: Quinn's rulings 19 and 9 of 2026-11-21, recorded in the roadmap session's run ledger, a private file,
> and quoted in §1 of `docs/specs/2026-12-01-amendment-draft-a-mac.md` (r2). Reviewed twice
> (`docs/reports/2026-12-01-draft-a-review.md`, `docs/reports/2026-12-01-draft-a-review-r2.md`) and signed by Quinn
> on ____ ("____").
>
> (1) In ruling 1 of 2026-09-17, as reaffirmed on 2026-09-29 (1), the words "a Windows desktop app" become "a desktop
> app for Windows and macOS" (ruling 19). The rest stands unchanged: no web app and no mobile app, and nothing
> building toward either; a phone still takes its own signed amendment.
> (2) The Mac build is signed and notarized under the company's Apple Developer enrollment (ruling 9, as the roadmap
> reads it). Only CI builds it, on GitHub's runners, and its secrets live only in GitHub.
> (3) *(Quinn words this)* Knowlu runs on macOS 14 or later. The Mac build declares 14.0 as its minimum, so an older
> Mac will not open it.
> (4) *(Quinn words this)* The Mac build is one universal download, for Apple silicon and Intel Macs alike. The size
> gate gets its Mac ceilings in the same commit that adds that build, and the commit message says why.
> (5) *(Quinn words this)* Each note, config file and journal or ledger line Knowlu writes takes the line ending of the
> system that writes it: CRLF on Windows, LF on a Mac. A one-line edit made in place keeps that line's own ending and
> every other byte. Generated JSON under `state/` is written the same on both systems. The engine reads either, and the
> same text on either system is the same note.
> (6) *(Quinn words this)* Nothing sync sends to the account carries a system's line ending: note bodies, journal
> records and the digests inside them are over `\n` text. Each desktop writes its own ending when it saves what it
> pulled.
>
> **What it replaces,** each by a marker, the body never rewritten: §2 (`:30`), §3's diagram (`:39-54`), §3.1's
> zyBooks/VHL fetch row (`:67`), §4.1 (`:91-103`), §5.6 (`:184-185`), ruling 1 of 2026-09-17 (`:444`), ruling 4's
> substitution sentence (`:499`), and Amendment 2026-09-29 (1) (`:554`). **When the other lines change:**
> `VISION.md:150`, `:158` and `:119`, and `CLAUDE.md:3`, `:103-108`, `:170` and `:173-175`, each in the PR that makes
> it stale, at v0.4.23 (the roadmap's 10.3). *(Quinn confirms or replaces this line at signing.)* **Not done by this
> amendment:** no code or page changes.

"**UNSIGNED**" becomes "**SIGNED by Quinn, <date>**" only on Quinn's own word, quoted the way `:439` and `:1253-1254`
quote it. The r2 review path is the expected name; the controller corrects it if the report lands elsewhere.

## Review r1: what was done

Review r1 (`docs/reports/2026-12-01-draft-a-review.md`) and the code fact-check that came with it.

- **I1.** Applied: §6's (1) now changes only the words, in the review's wording; §1 notes that ruling 19 keeps "No web app and no mobile app".
- **I2.** Applied: (3) to (6) carry C1 to C4's sentences in full; "When the other lines change" names every line instead of pointing at a question; the Authority line names this draft by path; the review slots are filled. Not applied: the review's sample answer calls "S1 to S3 in the signing commit" the roadmap's; roadmap `:2434` puts them at v0.4.23, so the block uses that.
- **M1.** Applied in U5.
- **M2.** Applied: C3's sentence is per file, with the mixed-vault case and `scaffold.rs:727-730` added to its evidence.
- **M3.** Applied: C4's sentence is about sync only, cites `write.rs:723-726` and `:746-752`, and says issue reports and coursework transport are outside it.
- **M4.** Applied: the `unverified` is replaced by commit `9f593aa2` (PR #90) and the legal amendment's `:50`.
- **M5.** Applied: all eight privacy lines are listed, with the two `site.rs` pins.
- **M6.** Applied: U6 names the saved mail sign-in (`:750-752`) beside ruling 12.
- **M7.** Applied: `planner` writes the plan, `contract-engineer` the test, `contract-reviewer` the review, each at Opus 5.5, xhigh.
- **M8.** Applied: Question 1 now recommends the roadmap's timing and gives `VISION.md:4`; Question 2 gives no date; §2's site paragraphs and the U list are cut. The draft is still past one page, because the fixes below added S10, the contract-list paragraph and C4's gap; no decision was cut.
- **Fact-check, U5.** Applied with M1; checked by search: no CR in the four JSON references, one CRLF in each read-model reference.
- **Fact-check, S7.** Applied: the temp-folder fallback (`main.rs:129`), the update-staging refusal (`commands.rs:702-706`) and `main.rs:124`'s direct read, given to M-07. Not applied in part: `commands.rs:705` does not read `LOCALAPPDATA`; it calls `app_data_root()` (`:703`) and only names the variable in its message.
- **Fact-check, terms.** Applied with M4. This draft has no shell; the commit is taken from the review and the fact-check, and the legal amendment's `:50` was read.
- **Fact-check, S9 timings.** Applied: S9 now uses the roadmap's v0.4.23 for the paragraphs `:2434` names, and says that `:170` and `:173-175` are this draft's additions at the same release; the v0.4.4 and v0.4.3 timings are dropped.
- **Missing, §3's diagram.** Applied: S7's marker also follows `:39-54`.
- **Missing, mail sign-in and relay store.** Applied in U6; the relay store stays with the roadmap's re-cut (`:1077-1080`), which already names it.
- **Missing, Credential Manager and §5.6 in the body.** Applied as S10, with markers at `:67`, `:499` and `:184-185`, and listed in the block's "What it replaces".
- **Missing, `README.md:8`.** Applied: listed after §2's table; it changes with v0.4.23's docs (M-25) and is not signed text.
- **Missing, privacy lines and the `site.rs` pin.** Applied with M5; `site.rs:225` also pins `:80`.
- **Missing, contract-list files and the device.** Applied: §5's contract-list paragraph, and C4's note on `device` (M-08, `unverified` on a Mac).
- **Missing, C4 enforcement.** Applied as C4's known gap after re-reading `sync.rs:1089-1095`, `:2342-2343` and `pystr.rs:91-92`: a CR row does not break a note, so the recommendation is a test case in M-09 and no code now, with `pystr::write_text` normalising on every system as the fix if ever needed.

### Cross-document read

A read across this draft, v0.4.3's design note (`docs/specs/2026-12-01-v043-shown-design.md`) and v0.4.4's spec (`docs/specs/2026-12-01-sources-in-the-console-design.md`).

- **C3 against v0.4.3's D6 and v0.4.4's D4.2 (Important).** Applied: C3's sentence and the block's (5) now cover a file Knowlu writes whole and each line it appends, and say a one-line edit made in place keeps that line's own ending and every other byte; C3's title follows. C3 gains "Whole and in place", which places a note write (`ingest.rs:118-125`, read through `read_text`, written whole through `write_text`) and v0.4.4's Add under the first sentence and v0.4.3's update-times edit under the second. The text was checked against `pystr.rs:84-98`, `write.rs:22` and `ledger.rs:38-46`. Not this draft's: v0.4.3's D6 should cite C3 and say it is that exception, and v0.4.4's D4.2 quotes C3's old words and should quote the new ones; Add's behaviour still matches.
- **§5 against v0.4.4's D12 and §8 Q2 (Minor).** Applied: §5's interface bullet says v0.4.4 builds the Windows half and its stub either way if Quinn answers its Q2 yes. §5 is outside the block, so no signed words change.

## Re-review: what was done

The re-review (`docs/reports/2026-12-01-draft-a-review-r2.md`) closed I1, I2, M1 to M8 and both cross-document items
asked of this draft. It found one new problem. Beyond the items below, only the layout changed: the review status line
at the top is new, and the questions now come last.

- **N1 (Important).** Applied as worded. (5) and C3's sentence now name each note, config file and journal or ledger
  line, and add "Generated JSON under `state/` is written the same on both systems". C3's evidence cites
  `grades.rs:584` and `commitments.rs:2230-2234`, each read at `d550ea45`, and C3's title follows the sentence. C3's
  last sentence is unchanged. The re-review also names sync's rollback (`engine/src/sync.rs:1303`), which puts a
  file's earlier bytes back; its fix gives no words for it, so none were added.
- **Cross-document quotes (Minor).** Not this draft's to change. v0.4.3's D6 and v0.4.4's D4.2 and D12 quote this
  draft's r2 words and line numbers, and their authors re-quote the signed (5) once Quinn signs.
- **For Quinn.** The re-review's four decisions are questions 1 to 4 below. Its third and fourth are questions 1 and 2,
  which keep their numbers because both reviews cite them. Question 5 adds §2's proposed words, which no question
  covered.

## Questions that are Quinn's

1. **When do `VISION.md` and `CLAUDE.md` change: at signing, or at v0.4.23?** **Recommend:** at v0.4.23, each line in
   the PR that makes it stale, as the roadmap says (`:2423-2425`, `:2434`) and as the block's "When the other lines
   change" reads. *Why:* `VISION.md` "states what holds now" (`VISION.md:4`), the app stays Windows-only until
   v0.4.23 (`HANDOFF.md:147-154`), and the markers send a reader to the signed amendment meanwhile.
2. **What does a pilot student with only a Mac get?** The homepage offers the pilot "For spring semester 2027, on
   Windows and Mac" (`site/index.html:443`), and what the pilot's students run is still open (roadmap Q23,
   `:2236-2238`). **Recommend:** answer Q23 with a line about the Mac: tell a Mac-only applicant the Mac build is not
   ready, give no date until the pace check after the sixth release (ruling 47, roadmap `:211-213`), and leave the
   page as Quinn chose it. *Why:* ruling 14 sets no fixed date (roadmap `:87`) and the Mac build is the 23rd release
   of 24 (`:628`), so no date given now could be kept.
3. **What does (5) cover?** **Recommend:** sign (5) and C3 as now worded, which is the re-review's N1 wording: notes,
   config files and journal or ledger lines take the system's ending, a one-line edit in place keeps its line's
   ending, and generated JSON under `state/` is the same on both systems. *Why:* that is what the engine does today
   (`engine/src/grades.rs:584`, `engine/src/commitments.rs:2234`), so the signed rule stays true with no code, where
   r2's "each vault file Knowlu writes whole" was false for those files.
4. **C1 to C4, the choices no ruling covers: the oldest macOS, one universal build, line endings and the wire.**
   **Recommend:** sign all four, with C3 as in question 3. *Why:* each is checked against the code or the pinned
   crates, and C4's known gap does no harm because sync hashes the text it reads back (`engine/src/sync.rs:1094-1095`).
5. **The words in §2 marked "Quinn words this"** (S2, S3 and S7 to S10). **Recommend:** take them as proposed, with the
   markers (S7, S10) going in at signing and the lines (S2, S3, S8, S9) at the time question 1 sets. *Why:* each
   changes only the words about the platform and keeps the rest of its sentence, the way ruling 19 changed S1.
