# Knowlu in the cloud — design

**Status: SIGNED 2026-09-09.** Quinn confirmed §1 (all twelve decisions) on 2026-09-09; §11 was ruled the same day — R3: keep both the academic-year price and the June–August pause; R1, R2, R4, R5, R6, R8 taken at their defaults (yes); R7 later — and §10 was applied to `VISION.md` in the same commit. Written 2026-09-09 as a draft. This spec redirects the product per Quinn's decisions of 2026-09-09 (§1) and supersedes, where they conflict, the Knowlu independent-app design (2026-09-04), the friends-shell design (2026-09-05), plan 3a's runtime tasks, and the plan-2/3/4 queue. It amends `VISION.md` (§10) and the product plan's open decisions. **Everything below that is not marked *decided* is a recommendation for Quinn to confirm or change.**

**Sources:** `VISION.md`; `docs/superpowers/specs/2026-09-04-knowlu-independent-app-design.md`; `docs/superpowers/specs/2026-09-05-knowlu-friends-shell-design.md`; `docs/superpowers/notes/2026-09-01-product-and-business-plan.md` (§2 AI architecture, §7 telemetry, §8 legal, §12 rulings); `docs/superpowers/notes/2026-09-01-market-pricing-and-distribution.md`; `docs/superpowers/notes/2026-09-09-knowlu-cloud-legal-landscape.md` (the legal briefing — §9 here summarises it and corrects one finding against Google's current pages); Google's *API Services User Data Policy*, *Workspace API User Data and Developer Policy* (2026-07-22), Gmail scope classification and restricted-scope verification pages, all read 2026-09-09.

---

## 1. Decisions of record (Quinn, 2026-09-09) — *decided*

| # | Decision | Consequence |
|---|---|---|
| D1 | **Build on the cloud, both meanings, CI first.** Releases are built and signed by CI; the backend is hosted. | Plan C0 (CI) is the first plan. The laptop leaves the release path; the updater keypair is regenerated and exists only in CI secrets. |
| D2 | **No free tier. One edition. $9.99/month. An account is required.** *(amended 2026-11-10 and 2026-11-17: $12.99 every 4 weeks, or $6.49 every 4 weeks billed $84.37 once a year; sales tax is added at checkout where it applies; no Pell price for now; see Amendments 2026-11-10 and 2026-11-17 at the end)* | The entitlement seam becomes "subscription active", checked at launch and cached; the "free tier runs with zero cloud calls" line in VISION is struck. |
| D3 | **All three judgments — enrichment, event verdicts, email triage — run in the cloud. No local runs.** Cheapest models that do the job. | Plan 3a's llama.cpp runtime, install UI and digest table are removed (C4). The judge *seam* stays; its tier 3 becomes an HTTP call to our service. |
| D4 | **The deterministic, offline-capable core stays in the app; everything that depends on the internet moves to the cloud — as much as possible.** *(amended 2026-09-17 — see the amendment at the end)* | The app keeps: vault, ranking, capacity, rendering, journal, scheduler, the deterministic parsers' *input fetch* for credentialed portals (§4.3). The cloud gets: accounts, entitlement, judgment, email ingestion, event feeds, sync, analytics, updates. |
| D5 | **Analytics:** (a) interaction events and (b) corrections to AI judgments, collected automatically under the ToS; (c) raw content only behind a separate opt-in; issue reports carry diagnostic context. | §6. Gmail-derived content is excluded from (c) by Google policy regardless of opt-in (§9). |
| D6 | **Deterministic measures:** rule promotion, an eval suite from corrections, grammars on every call, pinned models with logged prompt hashes. | §5.4. |
| D7 | **Cloudflare + Supabase.** No Firebase. | §3. |
| D8 | **A new repository, `knowlu`**, with fresh history; `quinn-ops` archived. | §7 — the cut. |
| D9 | **The vault is wiped, not migrated; Quinn re-onboards fresh at the repo cut.** Real users' vaults are plain folders the app creates. **Obsidian is dropped.** | §4.1, §7.3. Git leaves the product (C3). *(amended 2026-09-17 — see the amendment at the end)* |
| D10 | **Plan 2 Tasks 9–10, the three-day protocol, plan 3b, 3c and 4b are cancelled**; plan 2 Tasks 11–13 are executed as the repo cut. | Ledger ruling R-P2B-10. |
| D11 | Portal scraping (zyBooks, VHL) **stays on the device** — Quinn accepted this exception to D4 on the legal briefing's finding. | §4.3 "fetch on device, think in the cloud". *(amended 2026-09-17 — see the amendment at the end)* |
| D12 | **Email ingestion is Gmail OAuth (`gmail.readonly`), server-side.** Quinn chose it over forwarding on 2026-09-09 knowing the cost *(amended 2026-09-30: two paths, email forwarding to Knowlu and Gmail OAuth; see the amendment at the end)*: Google restricted-scope verification plus an annual CASA assessment before more than 100 users, and 7-day tokens until then. | §5.3. The verification track starts in C1 (it needs the site, the privacy policy and a verified domain) so C2 can ship it. |

---

## 2. What the product is now, in one paragraph

Knowlu is a $9.99/month Windows desktop app with an account. On the student's machine it keeps a plain-text vault it created itself, ranks the day deterministically, renders the page, and runs two slots a day. Everything that needs the internet or a model is a service we run: the account and its subscription, the judgments (what course is this, how long will it take, does this event matter, is this email a task), the Gmail account it reads with the student's permission, the event feeds we fetch, the journal we sync, the analytics we aggregate, and the releases we sign and serve. The app is a thin, honest client of that service — and it still shows today's ranking on a train with no signal, because the ranking never needed the service.

**Three VISION commitments, restated for this shape:** (1) *the engine is deterministic; judgment enters it as data* — unchanged, and the judgment now arrives over HTTPS instead of from a child process; (2) *the source of truth is plain text on the user's machine; the cloud judges, syncs and bills — it never owns the vault* — amended from "local-first, not a cloud service"; (3) *the AI never produces anything the user sends externally* — unchanged.

---

## 3. Architecture

```
student's PC                                              knowlu cloud
------------------------------------------------------    ------------------------------------------------------
knowlu.exe (Tauri)                                        Supabase
  console page (read model from the engine)                 Auth: email + password / magic link
  tray + scheduler (two slots a day, DST-aware)             Postgres: accounts, entitlements, judgments,
  sync client: journal up, fields/verdicts down  ------>      corrections, events, issues, rules, evals
  update check  --------------------------------------.     Storage: journal snapshots (encrypted)
knowlu-engine.exe (child process per step)            |     Edge Functions: /judge/*, /ingest/*, /gmail/*,
  coursework: fetch zyBooks/VHL with LOCAL credentials|       /events, /sync/*, /telemetry, /issues, /entitlement
     raw payload  --> POST /ingest/coursework  -------+--> Stripe: subscription, Customer Portal, Tax
  rank: deterministic; reads fields the sync wrote    |   Inference provider: zero-retention API, pinned models
  write/journal: every note write journaled first     |   Google: Gmail API (gmail.readonly, token held server-side)
                                                      |   Cloudflare Pages: site, privacy, releases/, latest.json  <--'
%USERPROFILE%\Knowlu\<Profile>\   the vault (plain files)
%USERPROFILE%\Knowlu\Backups\     local snapshots
%LOCALAPPDATA%\knowlu\            settings, logs, cache
```

### 3.1 What runs where — the rule and its exceptions

**Rule (D4):** if a step needs the internet or a model, it runs in the cloud. If it can run with the machine unplugged, it runs in the app.

| Concern | Where | Why |
|---|---|---|
| Vault (tasks, approvals, courses, state, config) | device, plain files *(amended 2026-09-17 — see the amendment at the end)* | VISION commitment 2 as amended; the user can open, edit, back up and leave with it |
| Ranking, capacity, `today` rendering, journal, IDs, frontmatter surgery | device (`knowlu-engine`) | deterministic, offline; the engine is already this |
| Scheduler (slots), tray, notifications | device | offline; a slot with no network still ranks and still shows yesterday's judgments |
| LMS calendar (`.ics` URL) fetch + parse | **cloud** (`/ingest/ics`) | needs the internet, no credential (a capability URL the user pastes once into their account, stored server-side encrypted) |
| zyBooks / VHL **fetch** | **device** (`knowlu-engine coursework`) | credentials must not leave Credential Manager (D11, §9) |
| zyBooks / VHL **parse + reconcile** | cloud (`/ingest/coursework`) receives the raw payload | "think in the cloud": one parser to fix when a vendor changes markup, no app release |
| Event feeds (ICS/Localist/Engage/HTML) fetch + roster | **cloud** (`/events`) | internet; HTML sources finally work — the server can run a headless fetch the desktop never could |
| Enrichment, event verdicts, email triage | **cloud** (`/judge/*`) | D3 |
| Gmail read (OAuth) | **cloud** (`/gmail/*`) | D12; the restricted-scope token lives server-side, encrypted, and never on the device |
| Email by forwarding (the Knowlu address) | **cloud** receives, screens and judges; **device** sets up forwarding and, with the saved sign-in, reconciles | Amendment 2026-09-30 |
| Rule table (tier 2), promotion, evals | cloud | D6; rules are per-account rows, applied server-side before any model call |
| Analytics ingest + aggregates | cloud | D5 |
| Issue reports | cloud | D5 |
| Updates | Pages + the in-app updater (already built) | D1 |
| Entitlement | cloud decides, device caches (72 h grace) | D2; a dead connection never hides today's page |

### 3.2 The judge seam, kept

Plan 3a's `judge::judge_task(item, heuristics, rules, model)` and its three tiers stay as the *shape*: tier 1 heuristics run on the device (course map, vendor effort — they are deterministic and offline); tiers 2 and 3 run in the cloud behind `POST /judge/task`, `/judge/event`, `/judge/email`. The engine's `Model` trait gets one production implementation, `CloudModel` (`ureq`, bearer = the account's session token, one call per item, `CALL_TIMEOUT` kept), and the scripted fakes in the tests keep working unchanged. `quinn-ops judge` → `knowlu-engine judge` still **always exits 0**: no network, no entitlement, a 5xx — all normal outcomes reported on stdout, never an amber tray.

**What moves out of the engine:** `runtime.rs` (the process), `inference.rs` (download/install/digest table), the settings row and the wizard offer. **What stays:** `judge.rs`, `judgelog.rs` (now also the client-side buffer for (b)), `enrich.rs` (the pass), `write::propose_amendment` (judge-once and amend cards are unchanged — a cloud judgment that disagrees with a field Quinn set still comes back as a card).

---

## 4. The device

### 4.1 Installation creates the vault — *decided (D9)*

The wizard no longer asks for a vault folder. On first run the app creates:

```
%USERPROFILE%\Knowlu\
  <Profile name>\          the vault: tasks/ approvals/ archive/ courses/ info/ issues/ profile/ state/ config/
  Backups\<Profile name>\  rolling local snapshots (default; the setting stays re-pointable)
%LOCALAPPDATA%\knowlu\     profiles.json, profiles\<id>\{settings.json, seen.txt, logs\}, updates\, cache\
```

- `%USERPROFILE%\Knowlu` is **visible** (VISION: every automation is editable text) and **not OneDrive-redirected** (`Documents` is, which is how a live token reached Microsoft's cloud on 2026-09-09). A tray item **Open vault folder** points at it.
- The vault is **not a git repository** and the app never assumes git exists (C3 removes `history.rs`'s git use). The journal is the history; snapshots are the rollback; the cloud copy is the disaster copy.
- **Uninstall never deletes `%USERPROFILE%\Knowlu`.** A separate *Delete my data* action removes the vault, the snapshots, the app data, and calls `DELETE /account` (which is also the access/deletion right §9 requires).
- Two Windows users on one PC get two `%USERPROFILE%`s and therefore two vaults with no code. Two *profiles* under one Windows user (a friend demoing on your machine) stay supported by `profiles.json`; the second one lands at `%USERPROFILE%\Knowlu\<Other name>\`.
- `config/runners.yaml` is written at birth with `scheduler: app` and this machine's `device:` (friends-shell decision 4) — unchanged.

### 4.2 Onboarding — the new wizard (C1)

1. **Sign in or create account** (email + password, or a magic link; 18+ attestation checkbox; ToS + privacy policy acceptance logged with version and timestamp).
2. **Subscribe** — Stripe Checkout in the system browser; the app polls `/entitlement` until active. (A 7-day trial is a *recommendation*; see §11.)
3. **LMS calendar URL** — pasted once; validated by `/ingest/ics` (fetches it, reports the course count); stored server-side, encrypted.
4. **Coursework logins** (optional) — zyBooks / VHL into Credential Manager, as today; a first fetch runs on the device and its payload goes to `/ingest/coursework` to prove the round trip.
5. **Connect Gmail** (optional) — Google sign-in in the system browser requesting `gmail.readonly` only; the token lands in our cloud, never on the device (§5.3). Until Google's verification is complete the step says so in one sentence (test users only, re-connect weekly) rather than pretending.
6. **Slots and timezone**, as today.
7. **Done** — the first slot runs immediately, and the first page shows today's ranking: VISION success criterion 5, first session.

No step asks for a folder. The one-sentence honesty line ("no Gmail/events/enrichment yet") from plan 4a goes away because those are now the service.

### 4.3 Fetch on device, think in the cloud — *decided (D11)* *(amended 2026-09-17 — see the amendment at the end)*

For zyBooks and VHL the device keeps doing exactly what `coursework.rs` does today up to and including the HTTP fetch with the student's own credentials (cookie jar, CAS ticket, `m3a` host — all of it), then **stops before parsing**: the raw assignment JSON / dashboard HTML goes to `POST /ingest/coursework` with the account token, and the response is the reconciled item list the engine writes into the vault through `write` exactly as `sync_coursework` does now. The deterministic parsers move server-side unchanged (they are pure functions over payload + config); the frozen `zybooks-parsed-reference.json` / `vhl-parsed-reference.json` become the service's own oracle tests. A vendor markup change becomes a server deploy, not an app release. Credentials never leave the machine, and our servers never hold a portal password — which is the whole point (§9 Q6).

### 4.4 What the app stops doing

Git commit/push/rebase (`history.rs`); the model runtime; the free-tier/entitlement-less path; the vault-folder picker; the `--vault` argument on the shortcut (the profile knows); the `scheduler: script` mode (there is no script).

---

## 5. The cloud

### 5.1 Accounts and entitlement (Supabase Auth + Stripe)

- **Identity:** Supabase Auth, email + password with email confirmation, plus magic-link sign-in. No social login at launch (one path to test, one path to support). Sessions are JWTs the app stores in Credential Manager under `knowlu/<profile_id>/session`; refresh is the SDK's; sign-out revokes.
- **Account row:** `accounts(id, email, created_at, tos_version, tos_accepted_at, privacy_version, age_attested_at, stripe_customer_id, status)`. **No birthdate, ever** — the 18+ attestation is a boolean with a timestamp (§9 Q2).
- **Entitlement:** `entitlements(account_id, plan, status, current_period_end, source)` written only by the Stripe webhook handler. The app calls `GET /entitlement` at launch and every 6 h; the answer is cached in `settings.json` with a **72-hour grace** so a dead hotel Wi-Fi never blanks today's page; past grace the page shows a banner and the slots keep ranking but the cloud steps are skipped as named steps (`judge (skipped: no entitlement)`), never a failed slot.
- **Billing:** Stripe Checkout (hosted) for sign-up, Stripe Customer Portal for cancel/update card, Stripe Tax for Kentucky and any other registrations. A cancel link is in the settings panel and in every billing email (§9 Q8). Summer auto-pause (VISION) is *recommended* as a Stripe pause_collection on a June–August schedule; **confirm** (§11). *(amended 2026-11-10 and 2026-11-17: no subscription has a summer pause; once Stripe Managed Payments is in effect for checkout, Knowlu is sold through Link; see Amendments 2026-11-10 and 2026-11-17 at the end)*
- **Deletion right:** `DELETE /account` cascades: entitlement cancelled at period end via Stripe, judgments/corrections/events/issues rows deleted, storage objects deleted, a tombstone `(email_hash, deleted_at)` kept 90 days for abuse control, then gone.
- **Anti-cracking, honestly:** the client is inspectable and always will be. What cannot be copied is server-side: the entitlement check every 6 h, the prompts and grammars (never shipped in the binary from C2 on), the parsers for credentialed portals (§4.3), the rule table, the sync. A patched client with no valid session gets no judgments, no ingestion, no sync — which is to say, it gets the deterministic ranking of an empty vault.

### 5.2 The judgment service (`/judge/*`)

One edge function per kind, one HTTP call per item, all three sharing a pipeline:

```
request {account, kind, item(by value: title, body[:1200], source, due, course?, …), heuristics_seed}
  → rules(account, kind).lookup(item)          tier 2 — per-account promoted rules + global rules
  → if incomplete: model(kind).judge(prompt, grammar)   tier 3 — pinned model, GBNF/JSON-schema constrained
  → validate (schema, confidence floor 0.6, known-course check against the account's course list)
  → log judgments(account, kind, item_id, tier, outcome, confidence, fields, model, prompt_hash, ms)
  → reply {verdict, tier, confidence}
```

- **Models:** per kind, pinned by exact id in a `models` table (`kind → provider, model_id, prompt_version, grammar_version, since`). Start with the cheapest tier that passes the eval suite (§5.4) — Haiku 4.5-class for all three; the eval decides, not taste. Changing a pin is a migration row with a date, so every historical judgment names the model that made it.
- **Determinism where it can exist:** temperature 0, constrained decoding, prompt hash logged; the eval suite re-runs on every prompt or pin change and blocks the deploy on regression.
- **Data minimisation, restated for the cloud:** the request carries what the prompt needs and nothing else (`config/ingest.yaml` never leaves the device — the 3a test survives as a client test); the log holds ids, field values, confidences and the four promotion features — **never the body**. Bodies are held in memory for the call and discarded; the provider is under zero-retention terms.
- **Rate and cost guards:** per-account daily caps per kind (enrichment 200, events 300, email 500 — all far above real use), a per-call timeout, and a monthly inference budget alert per account and global.
- **The engine's side:** `CloudModel` implements `judge::Model` and the two new traits (`EventModel`, `EmailModel`) by calling these endpoints; `knowlu-engine judge` is unchanged in shape and still exits 0. The heuristics tier stays on the device because it reads the vault; the seed it produces travels with the request.

### 5.3 Gmail — OAuth, server-side — *decided (D12)*

- **Scope:** `https://www.googleapis.com/auth/gmail.readonly` and nothing else at connect time. Calendar write scope is requested separately, only when the user approves their first calendar-event card (VISION: rare writes behind explicit approval); it is a *sensitive*, not restricted, scope and does not enlarge the assessment.
- **Where the token lives:** the refresh token is exchanged server-side and stored in Supabase Vault, encrypted, keyed to the account; the device never sees it. Disconnect revokes at Google and deletes the row.
- **What the service does, twice a day per account (aligned to the student's slots):** list messages from the last 7 days across the mailbox (the routine's "both the Crimson label and the personal inbox" rule generalises to every label, with user-excludable labels), skip any `gmail:<message-id>` already in the account's seen set, fetch each remaining message's headers and text part, run `/judge/email` under the five tiers (clear task → note; borderline / dated event / opportunity → proposal; information → dropped, with the noise definition), queue the results for sync, and **discard the message text** — the judgment row keeps the message id, the tier, the fields written and the confidence, never the body. Attachments are never fetched.
- **Limited Use, as engineering:** Gmail data is used only for this feature, which is prominent in the UI (the Decisions deck and the page name the source); it is transferred only to the inference provider to provide the feature, disclosed on the consent screen and in the privacy policy; no human reads it without the user's documented consent (the issue-report preview is that consent, and it scrubs by default); **Gmail-derived rows are flagged `origin = gmail_api` and the training export for opt-in (c) filters them out** — a test proves it. Per-user rule promotion on Gmail features is allowed ("that specific user's personalized model") and is the only learning done on it.
- **The verification track (Quinn-owned, long lead):** the Google Cloud project's consent screen needs a verified domain (`knowlu.com`), a homepage and a privacy policy at that domain, a scope justification and a demo video — all C1 deliverables — then restricted-scope verification ("several weeks") and the **CASA security assessment** (we access Gmail data through our servers, so no exemption applies): Tier 2 by an authorised self-scan where Google assigns it, a lab otherwise; renewed every 12 months from the Letter of Assessment. Until verification lands the app is in *Testing*: at most 100 test users, a tester warning screen, and refresh tokens that expire after 7 days — so the wizard's Gmail step says exactly that and offers to re-connect, and the pilot's Gmail feature is limited to named test users.
- **Campus accounts:** a Workspace admin can block third-party apps for `@crimson.ua.edu`; the wizard recommends the personal account (which is where Crimson mail already lands for anyone who forwards it) and shows *source went quiet* if a connected account stops yielding for 14 days. *(amended 2026-09-30: the pilot schools' student mail is Microsoft 365, read through email forwarding to Knowlu; see the amendment)* *(amended 2026-10-19, Quinn (L7 Q3, `docs/plans/2026-10-19-l7-named-issues-plan.md` §4): quiet = no message of any kind for 7 days, first firing on day 7)*
- **Dedup and budget:** `gmail:<message-id>` lines in `state/ingest-seen.md` keep working; the 15-proposals-a-day cap is the engine's, and the service counts what it has queued so it never proposes past it.

### 5.4 Deterministic measures — *decided (D6)*

1. **Rule promotion, server-side.** Nightly per account: a feature (`source`, `organizer`, `title_prefix`, `series`; for tasks `created_by`+`title_prefix`) whose model verdicts agree ≥ 3 times with no disagreement in 60 days becomes a `kind: rule` proposal delivered by sync into `approvals/`; approval (in the deck, as any card) writes the rule row; tier 2 then answers without the model. Global rules (same pattern across ≥ 20 accounts on the same campus source) are promoted by us, reviewed by hand, and versioned.
2. **The eval suite.** Every correction (b) is a labelled example: `(request, our verdict, the user's value)`. The suite is the last 90 days of corrections per kind plus a frozen seed corpus — **the archived `quinn-ops` vault's seven course notes, ~420 event verdicts and the journal's amend/override records, read once from the archive by a C2 task** — replayed against the pinned model on every prompt/pin change; a regression past a per-kind threshold blocks deploy.
3. **Grammars on every call**, JSON-schema-constrained where the provider supports it, GBNF otherwise; a reply that fails validation is a low-confidence outcome, never a write.
4. **Reproducibility:** model id + prompt version + grammar version + prompt hash on every judgment row; a judgment can be re-run and compared.

### 5.5 Sync (C3) *(amended 2026-09-17 — see the amendment at the end)*

- **Up:** the journal is already an append-only, per-day, `ts`-ordered ledger. The client uploads new journal records (and the note text they produced) to `/sync/push`; the server stores them per account in Storage (encrypted at rest; client-side encryption with an account-derived key is *recommended* for note bodies — **confirm**, it costs server-side search and nothing else we need today).
- **Down:** the service's own writes (judgment fields, Gmail-derived notes, event verdicts, rule proposals) are queued as journal-shaped records the client pulls at `/sync/pull` and applies through `write` — so every cloud write is journaled on the device exactly like a local one, with `actor: agent:knowlu.<kind>` and judge-once intact.
- **Second device:** replaying the journal onto an empty vault reconstructs it — the migration script already proved the shape. Conflicts (two devices editing one field offline) surface as amend cards, never silent merges (VISION).
- **Backups:** the local snapshot tick stays; the cloud copy is the durable one. "Restore from cloud" is a wizard entry point.

### 5.6 CI and releases (C0) — *decided (D1)*

- `.github/workflows/ci.yml`: on PR/push — `cargo test --workspace` on `windows-latest`, 0 warnings enforced (`RUSTFLAGS=-D warnings` with the one `.rsrc` linker line allowed by grep), the static-assets and no-console guards, `cargo bloat` size gate for the engine (< 6 MiB).
- `.github/workflows/release.yml`: on tag `v*` — build both crates, stage the sidecar, Trusted Signing via `signtool` with the Azure credentials in repository secrets (OIDC federated login, no stored client secret if Azure allows it for the account), Tauri updater signature with the **regenerated** minisign key held only as a secret, produce the NSIS installer + `.sig` + `latest.json`, publish to Cloudflare Pages (`site/releases/`), attach to the GitHub release. `scripts/release.ps1` becomes the local dry-run of the same steps, never the shipping path.
- The app already has the updater (plan 4a): checks on launch and daily, never mid-slot. Nothing to add but a public key rotation.

---

## 6. Analytics and issue reports — *decided (D5)*

| Class | What | How collected | Consent basis |
|---|---|---|---|
| (a) Interaction events | the existing `uievents::ACTIONS` set (`object_seen`, decide, snooze, tick, view changes …) with `account_id` instead of a device name | the device's `state/events-ui/` ledger, batched to `/telemetry` at each slot; ≤ 1 KB per event; no free text | ToS + privacy policy at sign-up; disclosed plainly |
| (b) Corrections | every human override of a judged field (`journal` records with `via: dashboard` on a field the agent set, amend-card decisions, snoozes of proposals, declined events) — `(item_id, field, ours, theirs, kind)` | derived from the journal at sync; **no note body** | same |
| (c) Raw content | note bodies and event descriptions — for model improvement; **never Gmail-derived text** | a separate settings toggle, default **off**, its own screen listing what/why/how long, logged with policy version, delete-on-revoke; Gmail-derived rows are excluded by the `origin` flag and a test | explicit, unbundled, revocable opt-in |
| Issue reports | *Report an issue* in the tray: last 200 lines of the app + engine logs, app/engine build shas, OS build, profile id, vault shape counts (never names), the current view's payload keys; **shown to the user on a preview screen with tokens/emails scrubbed, editable, then sent** | on demand | the act of sending |

Aggregation rules from the product plan §7 survive: dashboards read aggregates; a slice under a minimum cohort (n < 10) is not shown; nothing in (a)/(b) is a course name or a title. What (a)+(b) answer that we actually wanted: is the ranking agreed with (override rate per field per kind), where do judgments go wrong (correction rate per source/campus), does the morning ritual hold (first-open time, `object_seen` dwell), retention.

**On "as much as legally allowed":** the design collects what has a named use. The legal briefing's cheapest compliant path is *one privacy policy, universal rights, no sale* — that is also the trust posture universities police. If a use appears that needs more, it is added with a policy version bump, not by default.

---

## 7. The repo cut — *decided (D8, D9)*

### 7.1 The `knowlu` repository

Fresh orphan history from the `quinn-ops` `main` HEAD of cut day (secrets and the personal vault never enter it; `PROVENANCE.md` names the source sha). A Cargo **workspace**: `engine/` (crate `knowlu-engine`, lib `knowlu_engine`, bin `knowlu-engine.exe`), `app/` (crate `knowlu`, bin `knowlu.exe`), `cloud/` (Supabase migrations + edge functions, Workers), `site/`, `scripts/`, `docs/{specs,plans,notes,reports,surface,procedures}`, `.github/workflows/`. `.gitattributes`: `* text=auto eol=lf`, `*.ps1 text eol=crlf`, `engine/tests/fixtures/** -text` (the frozen references are bytes; the engine still translates CRLF on every *vault* read/write because users' vaults are whatever they are). One release profile at the root. The full move/stay list is recorded in `PROVENANCE.md` and was accepted by Quinn verbatim on 2026-09-09.

**Stays in `quinn-ops` (archived, read-only, private forever):** the vault and its whole history, the Python reference engine and its 688 tests, the cutover harness, the cloud-routine prompt, every pre-Knowlu spec/plan/report, Obsidian's files.

### 7.2 Cut day (this week), in order

1. The prepared `knowlu` tree passes its gates (workspace builds, both suites green at 0 warnings, fresh-clone check, stale-name grep empty). `gh repo create knowlu --private`; push `main`.
2. Build `knowlu.exe` + `knowlu-engine.exe` from it (release).
3. Quit the running Knowlu. `Unregister-ScheduledTask quinn-ops-local-runner`. Disable the cloud routine's trigger at claude.ai/code/routines (a UI action, by hand, once — the same off-switch the starvation doc named; nothing else about the routine is touched).
4. Run the new build's **current** wizard (plan 4a's): profile "Quinn Hall", vault folder `%USERPROFILE%\Knowlu\Quinn Hall` (the picker still exists until C1 removes it), LMS URL, zyBooks/VHL logins, backup `%USERPROFILE%\Knowlu\Backups`, slots 12:00/18:00. The vault is app-scheduled from birth. First slot runs; today's page shows.
5. Repoint the Start-menu shortcut at the new `knowlu.exe` (no `--vault`); autostart re-registers itself on launch.
6. `quinn-ops`: remove the worktrees, leave the checkout on `main`, `gh repo archive`. Delete `%LOCALAPPDATA%\quinn-ops\{dual,rehearsal,scratch,shots}` and the old `KnowluBackup\profile_*` mirrors once the new vault has taken two clean slots.
7. Docs: `knowlu/HANDOFF.md` gets the cut recorded; this spec and the legal note move to `knowlu/docs/`; memory updated.

**The judgment gap** starts at step 3 and ends when C2's first endpoint is live: no enrichment, no event verdicts, no email triage in between (Gmail returns for Quinn as a test user as soon as C2's reader exists; for everyone else when verification lands). Coursework, LMS ingestion (still on-device until C1 moves it), ranking, capacity and the page all work. Accepted by Quinn 2026-09-09.

### 7.3 What is deliberately lost, and where it survives

Hand-written course notes with grade weights, ~420 event verdicts, every correction in the journal, `config/planning.yaml` and `week_template.yaml`, `profile/*.md`, `course_map` pins, task `progress` hours. All of it is in `quinn-ops`'s history. §5.4 reads the first three out once as the eval seed; the rest is re-entered through onboarding and daily use, which is the point of onboarding fresh.

---

## 8. Testing and oracles

- **Engine:** unchanged guards — `oracle.rs` (golden `today.md` on three fixture vaults), `surface_oracle.rs` (three surface references), `no_console.rs`, `dependency_boundary.rs` (now also forbids `tauri` and any cloud SDK in the engine; the engine talks HTTP with `ureq` and nothing else), the eight Python-written references frozen, the three Rust ones regenerable only with a reviewed diff. `CloudModel` is tested against a loopback `TcpListener` (the 3a rule: `127.0.0.1` only, joined before return); no test reaches the network.
- **Service:** the moved parsers keep their oracles (`zybooks-parsed-reference.json`, `vhl-parsed-reference.json` become fixture tests of `/ingest/coursework`); every edge function has a request/response contract test; the eval suite (§5.4) is a CI job with its own threshold file.
- **App:** `static_assets.rs` pins the wizard's step set and the absence of any `http(s)://` in static files; `scheduler.rs` tests the skip-as-named-step behaviour for `no entitlement` exactly as for `no ics_url`.
- **End to end:** a scratch profile against a **staging** Supabase project (the same edge functions, a test Stripe key, a sink inbound address) — `scripts/scratch-vault.ps1` grows a `-Staging` switch. Never the production project from a dev machine.
- **Line endings:** `git ls-files --eol` is a CI check: `.rs/.md/.toml/.json` are `i/lf`, `.ps1` are `i/crlf`, fixtures are `attr/-text`.

---

## 9. Legal — what the briefing forces, and one correction

The full briefing is `docs/superpowers/notes/2026-09-09-knowlu-cloud-legal-landscape.md` (943 lines, sourced). It is a landscape for a lawyer, not advice. Design consequences, by area:

| Area | Rank | What this design does |
|---|---|---|
| **Gmail restricted scopes** (`gmail.readonly` **and** `gmail.metadata` are restricted; only `gmail.labels` is not) | **blocking for Gmail beyond 100 users — a long-lead track, not a stop** | **D12: Gmail OAuth, server-side, Quinn's choice.** Restricted-scope verification (weeks; needs the verified domain, homepage, privacy policy, scope justification, demo video — C1) then the annual CASA (we access Gmail data through our servers, so no exemption). Until then: Testing mode, 100 test users, 7-day tokens, said plainly in the wizard. **Correction to the briefing:** Google's restricted-scope page (read 2026-09-09) says the assessment applies to "every app that … has the ability to access data from or through a third-party server" and that on-device-only apps are exempt — the briefing said the exemption was gone. Irrelevant to this design, recorded so nobody builds on the wrong sentence. |
| **Workspace API policy 2026-07-22** — no training "beyond that specific user's personalized model"; Limited Use; no human reading without consent | binding on all Gmail data, always | `origin = gmail_api` rows are excluded from (c) by the export filter and a test; per-user rule promotion is allowed; message text is discarded after judgment; the issue-report preview is the documented consent for any human look; the inference provider is the only transfer and is disclosed. |
| **Portal scraping** (zyBooks / VHL ToS forbid credential sharing; *Van Buren*, *Power Ventures*; Ala. Code § 8-38 SPII) | blocking if server-side | **D11: fetch on device, never store a portal password server-side.** Rate-limited, stops on a vendor block, the ToS tension is disclosed in the wizard step. |
| **Minors / contracts** (Alabama majority 19; § 26-1-1(f) makes 18-year-olds' contracts binding; Kentucky 18; COPPA < 13) | before widening | 18+ attestation checkbox at sign-up, boolean + timestamp, **no birthdate**. Under-18s are declined with a one-line reason. |
| **Subscriptions** (ROSCA, California ARL 2025, NY GBL § 527-a; the FTC click-to-cancel rule vacated 2025-07) | before first paid sign-up | Stripe Checkout with the terms checkbox, Customer Portal cancel link in-app and in every billing email, an annual reminder email, a 3-year consent log. |
| **Privacy notice, universal rights** (CalOPPA; state comprehensive laws not triggered at pilot scale; Alabama APDPA effective 2027-05-01 at 25,000 consumers) | before any non-founder user | One privacy policy on the site and in the wizard; access / export / correct / delete implemented for everyone (`DELETE /account`, `GET /account/export`); "we do not sell or share" stated and true. |
| **Alabama breach law** (§ 8-38: email+password pairs and OAuth tokens are SPII; 45-day notice) | before widening | We hold email + password hashes (Supabase) and session tokens: encrypt at rest, a one-page incident plan, a named contact. No portal passwords server-side (D11) keeps the SPII surface to the account itself. |
| **Sales tax** | before first Kentucky sale | Stripe Tax; register in Kentucky (6% on SaaS since 2023); get Alabama's answer in writing. |
| **FERPA, SOPIPA-family student laws** | none | FERPA binds institutions, not a student-chosen app; the student laws are K-12. Nothing to build; never market to K-12; never touch an LMS API token (unchanged since day one). |
| **University policies** | later | Never request campus SSO credentials (true today); design for a Workspace admin blocking third-party apps on the campus account (personal-account path, visible *source went quiet*). Read UA's and UK's acceptable-use pages by hand before the pilot widens — they would not render for the fetcher. |
| **Issue reports** | later | The preview-and-scrub screen (§6) is the whole requirement. |

**Questions for the lawyer** are listed at the end of the briefing; the two that matter most before the first paid sign-up are the 18+ gate in Alabama and the subscription cancel flow.

---

## 10. Amendments to VISION.md — a diff for Quinn to approve

```
 ## Design commitments
-2. **Local-first.** Not a cloud service that owns user data. The source of truth is plain text files
-   on the user's machine.
+2. **The source of truth is plain text on the user's machine.** The cloud judges, syncs and bills;
+   it never owns the vault. A user can open the folder, copy it, and leave with it.

 ## Product end state
-- **Local extraction, cloud generation.** Embedding and extraction models stay on the device, because
-  that is where raw personal content is touched; templated proposal generation goes to a
-  zero-retention cloud provider. ~1–2 GB resident locally (plan §2.4).
+- **Judgment is a service.** Extraction and classification run in our cloud against zero-retention
+  inference, grammar-constrained, model-pinned, logged by id. Nothing model-shaped ships in the app.
+  The one thing that stays on the device is the fetch that needs the student's own credentials
+  (fetch on device, think in the cloud).
-- **Sync replays the journal**, encrypted client-side, over storage the user already trusts. Device
-  pairing over accounts. Conflicts surface as proposals, never silent merges (plan §4).
+- **Sync replays the journal** to the account's own storage in our cloud. Accounts over device
+  pairing. Conflicts surface as proposals, never silent merges.
-- **Telemetry is structured events computed on-device**, aggregates only, opt-in, minimum cohort size
-  before any slice is usable. Never raw content — "depersonalized" does not survive a unique course
-  schedule (plan §7).
+- **Telemetry:** interaction events and AI corrections are collected under the terms, keyed to a
+  pseudonymous account id, read only as aggregates with a minimum cohort; raw content only behind
+  a separate, revocable opt-in. Never Gmail-API-derived content, by policy.
-- **A free tier must run with zero cloud calls.** Free is local-only, so the deterministic engine
-  has to be complete on its own. An entitlement seam belongs with local profiles, since both
-  partition the same thing: what this installation is allowed to do (market doc §8.4, §10.3).
+- **One edition, $9.99/month, an account required.** The deterministic engine is still complete on
+  its own — that is what keeps today's page on the screen when the network is not — but nothing is
+  free of an account. The entitlement is the subscription, checked by the service and cached on
+  the device with a grace window.
-- **Onboarding and local profiles are near-term.** A per-user vault, settings and credential store,
-  and a first-run flow. Hosted accounts are a *separate, later* decision, needed only for
-  cross-device sync and billing.
+- **Onboarding creates the vault.** The app makes `%USERPROFILE%\Knowlu\<Profile>` itself; nobody
+  picks a folder. Hosted accounts are the first step of onboarding, not a later decision.

 ## Standing rules that must survive every phase
+- **Credentials for the student's own portals never leave the student's machine.** The cloud may
+  hold the account's own secrets (session, LMS capability URL) encrypted; it never holds a portal
+  password.

 ## Open decisions
-| Hosted accounts vs local profiles only | **Local profiles now**; hosted deferred until sync or billing needs one |
+| Hosted accounts vs local profiles only | **Decided 2026-09-09: hosted accounts, required** |
-| Cloud inference provider (zero-retention required) | Not selected |
+| Cloud inference provider (zero-retention required) | Anthropic API, cheapest model that passes the eval suite per kind; provider pinned per kind, swappable behind the seam |
-| Sync: user's own storage vs our encrypted relay | Leaning user's own storage as the default |
+| Sync: user's own storage vs our encrypted relay | **Decided 2026-09-09: our storage (Supabase), per account** |
-| Price: **$9.99/mo, $69.99/academic year**, permanent free tier | Recommended, not committed (…) |
+| Price | **Decided 2026-09-09: $9.99/mo, no free tier.** The academic-year price and the summer pause are open (§11) |
-| The free/paid boundary | **Closed in principle** (…) |
+| The free/paid boundary | Moot: there is one edition |
-| Telemetry final scope | Structured events agreed; scope not set |
+| Telemetry final scope | **Decided 2026-09-09:** §6 of the cloud design |
-| Legal read on scraping and minors | **Not started — highest-priority external dependency** (plan §8) |
+| Legal read on scraping and minors | Landscape written 2026-09-09; a lawyer before the first non-founder paid sign-up |
-| Making this repo public | **Blocked.** Requires credential rotation, then `git filter-repo`, then splitting the vault out of the code repo — in that order (plan §12) |
+| Making the code public | `quinn-ops` stays private and archived; `knowlu` has no secrets in its history by construction (the fixtures carry the founder's coursework titles — replace them with synthetic vaults before any public release) *(amended 2026-09-29, ruling 13: public since 2026-09-29, fixtures not replaced)* |
```

> **Amended 2026-09-16 (Quinn's ruling): see the Amendment section at the end.** (The "Cloud
> inference provider" row of the "Open decisions" diff above, naming Anthropic, is superseded.)

The "People" amendment, the tutoring/SetNForget/content domains, the success criteria and the other standing rules are unchanged.

---

## 11. Recommendations — ruled 2026-09-09

Quinn's word, 2026-09-09: **R3 — keep both** the academic-year price and the June–August pause ("we'll have to keep it"). Every other row stands at its default.

| # | Recommendation | Ruling |
|---|---|---|
| R1 | Start the Google verification track in C1 week 1 — domain, privacy policy, consent screen, demo video — so it is not on C2's critical path | yes (default) |
| R2 | A 7-day free trial on the $9.99 plan (card up front, cancel any time) — the first-session moment is the retention lever and a wall before it costs more than a week of inference | yes (default) *(amended 2026-11-10: the trial is 14 days; see Amendment 2026-11-10 at the end)* |
| R3 | Keep the $69.99/academic-year price and the June–August pause as Stripe options | **both kept — Quinn, 2026-09-09.** *(amended 2026-11-10: there is no academic-year price or term, and new subscriptions have no summer pause; see Amendment 2026-11-10 at the end)* The pause is the one thing nobody else does; it halves summer revenue and that cost is accepted. Implemented as a Stripe `pause_collection` schedule (C1) |
| R4 | Client-side encryption of note bodies in sync (account-derived key) | yes (default); it forecloses server-side search we do not need *(amended 2026-09-17 — see the amendment at the end)* — **reversed** |
| R5 | Global rules (cross-account promotion on shared campus sources) reviewed by hand before activation | yes (default) |
| R6 | Staging Supabase project + test Stripe from day one | yes (default) |
| R7 | Replace the three fixture vaults with synthetic ones before any public code release | later; noted in `PROVENANCE.md` *(amended 2026-09-29, ruling 13: public since 2026-09-29, fixtures not replaced)* |
| R8 | Anthropic as the launch inference provider (zero-retention API terms; the eval suite picks the model) | yes (default) **Amended 2026-09-16 (Quinn's ruling): see the Amendment section at the end.** |

---

## 11a. Rulings after signing

| Date | Ruling (Quinn) | Consequence |
|---|---|---|
| 2026-09-09 | **The LMS calendar link is captured by a sign-in window, not pasted.** The wizard opens the campus LMS in a pop-up window; the student signs in there themselves (campus SSO + Duo, in their own session); the app then navigates that window to the calendar's share page itself and keeps **only the calendar link**. No credential is asked for, stored or replayed; the window's session data is discarded after capture. | Amends §4.2 step 3. C1 delivers it behind one swappable module with a feasibility spike first (Quinn present for the SSO login) and the paste-a-link path as the fallback for a campus whose pages defeat it. Standing rule unchanged: never request campus SSO credentials — the student types them into the LMS's own page, never into ours. The university-policy read (§9) must cover the flow before the pilot widens. *(one exception: Amendment 2026-09-29, ruling 12)* |
| 2026-09-09 | **The personal calendar is connected first, together with the school one.** Quinn's cut-day note: the current wizard never asks for the busy-time calendar (`calendars:` in `config/ingest.yaml` stays empty) and the first page was empty until a slot ran. The C1 wizard's first connection step is *Connect your calendars*: school (the sign-in window above) and personal. | Amends §4.2: the calendar step precedes coursework logins and Gmail. **C1** delivers the personal calendar by its secret iCal address (validated on the device, stored server-side as a `sources` row of kind `calendar_ics`, written to the vault's `calendars:` so today's engine counts busy time), and every wizard finish runs the first slot at once (§4.2 step 7 — now also true of the pre-C1 app, `scheduler::needs_first_run`). **C2** adds Google sign-in for the same panel — one Google connect for `calendar.readonly` first (a *sensitive* scope: lighter verification, no CASA) and `gmail.readonly` incrementally — with the calendar fetch server-side beside `/ingest-ics`; until C2 lands, the secret address is the path. |
| 2026-09-09 | **The first run after onboarding must land a usable page.** Quinn's first slot on the fresh vault: 28 course-less tasks, no zyBooks or VHL work, four items already past due (one from 2025). Diagnosis: (1) the wizard stores portal logins but never maps the discovered zyBook / VHL section to a course, so `coursework` skips them as "not in config"; (2) Blackboard's gradebook feed carries no course text, and the fresh vault has no `course_map` pins and no `courses/` notes, so every task is `course: null`, effort 1.0, `needs_enrichment: true` (the accepted judgment gap made visible); (3) a first ingest creates every item in the feed's window, including ones due before the vault existed. | Three rulings. **R-OB-1 (C1 + C2):** onboarding maps coursework sources to courses — after the first fetch the discovered books and sections are shown with a suggested course and confirmed by the student; an unknown book on a later run is a proposal, never a silent skip (`/ingest-coursework` reconcile). **R-OB-2 (C1):** the school sign-in window also captures the enrolled course list (Blackboard's own API for the signed-in student) and seeds `courses/` and `course_map` codes; part of the sign-in spike's go/no-go. **R-OB-3 (C2, and the device's `ingest` until then):** a first ingest never creates a task already past due — such items are recorded as seen and archived as `imported-past`, so the first page shows the future. Enrichment (C2's `/judge-task`) remains the answer to course and effort for items the map cannot place. |
| 2026-09-09 | **The school is chosen from a searchable list of every US college and university**, not from two radio buttons. | Amends §4.2 (C1's wizard). **R-OB-4:** the list is derived from the federal IPEDS *Institutional Characteristics* file (NCES, ~6,400 Title IV institutions, public domain): `UNITID`, name, city, state, web host — bundled as a compact static asset regenerated by a script that records the source file and date; a typeahead in the wizard; "my school isn't listed" falls back to free text. The chosen school writes `campus:` (unitid, name, state) into the vault's config; `scaffold::CAMPUSES` becomes the *curated* layer (today UA and UK) that adds event feeds and the LMS kind on top of the list; an uncurated school gets no event feeds and its LMS kind from the sign-in window (or asked). Timezone is suggested from the state, the OS zone as the default. The community `university-domains-list` (MIT) may be merged later for campus e-mail domains. |
| 2026-09-09 | **Quinn's first onboarding is reset**; he re-onboards once the C1 wizard carries R-OB-1/2/4. | The first vault and profile were archived under `%LOCALAPPDATA%\knowlu-pre-cut-2026-09-09\attempt-1\`; until then he has no daily page unless the old runner task is re-registered from its saved XML. |
| 2026-09-09 | **Grades are wanted** from the same signed-in session, later. | Not designed. The same window could read the student's own grade pages; it waits on the policy read and on C1's link capture proving out. Listed in §13. *(amended 2026-09-29, rulings 7 and 12: designed and built before the policy read, UA's read at MVP exit; the released app never offers or uses the kept session at a school without a recorded read)* *(suspended until 20 paying users: Amendment 2026-09-30, A13)* |
| 2026-09-09 | **Cut day proceeds with the current wizard**; the account requirement arrives with C1 and existing installs are adopted in place (sign-in on first launch after C1, no re-onboarding). The current wizard's defaults become `%USERPROFILE%\Knowlu` (vault parent) and `%USERPROFILE%\Knowlu\Backups` (backups) — the folder question itself goes away in C1 (§4.1). | A one-line change on `main` before C1 branches; C1's plan gains an "adopt existing install" task. |

---

## 12. Plans, in order

| Plan | Delivers | Gate to start |
|---|---|---|
| **The cut** (this week) | the `knowlu` repo live; Quinn onboarded fresh at `%USERPROFILE%\Knowlu\`; scheduled task and cloud routine off; `quinn-ops` archived; plan 2 Tasks 11–13 done by construction | the prepared tree passes its gates |
| **C0 — CI release** | `ci.yml`, `release.yml`, Trusted Signing + regenerated updater key in secrets, first tagged release served from Pages, the in-app updater proven end to end from a CI build | the cut |
| **C1 — accounts and the new wizard** | Supabase project (prod + staging), Auth, Stripe subscription + webhooks + Portal + Tax, `/entitlement` with the 72 h cache, the wizard of §4.2 (no folder step, 18+ attestation, ToS/privacy acceptance), `DELETE /account` and export, telemetry ingest for (a) and (b), issue reports with the preview screen, privacy policy + ToS pages on the site, **the Google OAuth consent screen submitted for restricted-scope verification** | C0 |
| **C2 — the judgment service** | `/judge/{task,event,email}` with pinned models and grammars, `CloudModel` in the engine, `/ingest/ics` and `/ingest/coursework` (parsers moved, oracles moved), `/events` (feeds + roster server-side, HTML sources working), the Gmail reader (`/gmail/*`; test users until verification, everyone after CASA) and the email tiers, rule promotion + the eval suite seeded from the archive; **closes the judgment gap** | C1 (needs accounts to key everything) |
| **C3 — sync** | `/sync/push`, `/sync/pull`, journal replay, restore-from-cloud, second-device support; `history.rs`'s git removed; local snapshots kept *(amended 2026-09-17 — see the amendment at the end)* — the order from here is C3′ → C5 → C4 → the pilot *(amended 2026-09-29, ruling 10)* | C2 |
| **C4 — removal** | plan 3a's runtime/inference code, the settings row, the wizard offer, `SUPPORTED_RUNTIMES`, the (c)-toggle UI landing, the pilot widening checklist (lawyer sign-off, UA/UK policy read, Kentucky tax registration) *(amended 2026-09-29, ruling 10)* | C3 |

Each plan is written with the writing-plans skill from this spec, carries a fidelity ledger against §1's decisions and §10's amendments, and is executed subagent-driven in the `knowlu` repo — except the cut, which is a procedure with Quinn at the machine.

---

## 13. What this spec does not decide *(amended 2026-09-17 — see the amendment at the end)*

The console's visual redesign (parked by Quinn 2026-09-07); mobile; email ingestion by forwarding *(decided: Amendment 2026-09-30; email forwarding to Knowlu, on AWS SES, because Cloudflare Email Routing rejects DMARC failures)*; a second campus's specifics; the co-founder question; the exact per-kind model ids (the eval suite's job); reading grades from the student's signed-in LMS session (wanted — §11a) *(decided: Amendment 2026-09-29, rulings 7 and 12; the grades spec)*. (The academic-year price and the summer pause were open when this was drafted; both were kept on 2026-09-09 — §11 R3.)

---

## Amendment 2026-09-16 — the inference provider (ruling R8 amended by Quinn)

**R8 is amended.** The launch provider is no longer Anthropic's own API. It is **OpenRouter**,
pinned per request to one named, zero-retention upstream per judgment kind — never routed
dynamically and never allowed to fall back to a second host: **CoreWeave** for the `task` and
`event` kinds, **DeepInfra** for the `email` kind. The two models, their precision and their
prices, as pinned in `cloud/supabase/migrations/20260916000100_provider_swap.sql`:

| kind | model | precision, host | usd / M tokens in, out |
|---|---|---|---|
| `task` | `ibm-granite/granite-4.2-8b` | bf16, CoreWeave | 0.10, 0.15 |
| `event` | `ibm-granite/granite-4.2-8b` | bf16, CoreWeave | 0.10, 0.15 |
| `email` | `qwen/qwen3.5-35b-a3b` | fp8, DeepInfra | 0.14, 1.00 |

Every request carries `provider.order`, `allow_fallbacks: false` and OpenRouter's zero-data-retention
flag; a request the named host cannot honour on every point is refused, not silently answered by a
different host. This costs about **$0.24 a month for a typical student and $0.87 for a heavy one**,
against **$1.73 and $6.44** on the Anthropic pin R8 originally named (§2 and §6 of the scoping note
below).

**§5.2's "zero-retention" claim was not true of the provider R8 actually named.** Anthropic's
commercial API is a self-serve tier that retains prompts up to 30 days by default (up to two years on
a detected violation); it is not on zero-retention terms without a sales conversation this product
never had. That inaccuracy runs wherever this spec repeats the claim — the architecture diagram's
"Inference provider: zero-retention API, pinned models" (§3), §5.2's "the provider is under
zero-retention terms", and the line §10 actually applied to `VISION.md` on 2026-09-09, "our cloud
against zero-retention inference, grammar-constrained, model-pinned, logged by id" (§10, ~line 275)
— and none of those sentences is rewritten here (§10 is a historical diff and the rest of the body
stands as written); this amendment is the correction of record. The claim **is**
true of the pinned endpoints named above, and it is enforced per request rather than assumed from
an account-level setting: every call the adapter sends carries the pinned row's `route` — one
named upstream, `allow_fallbacks: false`, `zdr: true`, `require_parameters: true` — and
`_shared/judge_openrouter.ts`'s `assertPinnedRoute` refuses to send anything the row does not
carry that pin for, before any fetch (whole-branch review I1); CoreWeave's and DeepInfra's own
zero-retention terms cover the upstream that actually reads the text.

This rests on `docs/notes/2026-09-16-inference-provider-and-model-scoping.md` (Quinn's ruling of
2026-09-16 on that note's option 1, option 1 being "per-kind pins on one zero-retention host") and
the four research reports behind it —
`docs/reports/2026-09-16-inference-scoping-{legal-floor,provider-offers,model-capability,host-check}.md`,
the last written after Quinn's ruling to find which host actually serves both picks self-serve —
and `docs/plans/2026-09-16-inference-provider-swap-plan.md`, the five-task plan that carried it out.

**The eval suite still picks the model.** Nothing about how a pin is chosen or validated changes:
`cloud/eval/run_eval.ts` replays the seed against whichever model a `models` row names and blocks a
regression past `cloud/eval/thresholds.json` on any PR that touches a prompt, a schema or a pin —
before this amendment against Anthropic's Haiku 4.5, after it against the two models above, and
against whatever is pinned next.

## Amendment 2026-09-17 — desktop only, the account vault, the relay fetch (Quinn's rulings of 2026-09-17) — **SIGNED by Quinn, 2026-09-17**

Written by the controller from the discussion of 2026-09-17, which began with Quinn's question
whether the design accounted for a student reaching their data from several devices, and ended
with six rulings. Signed by Quinn on 2026-09-17 ("Signed."), the same day, in the session that wrote it; every
plan argues from it, and the paused C3 branch does not resume as written. As with the amendment of 2026-09-16, the body of this spec is
not rewritten: the rows and sentences it supersedes carry a marker pointing here, and this section
is the correction of record.

**Ruling 1 — desktop only.** Knowlu is a Windows desktop app, and that is the product. There is no
web app and no mobile app in the plan; the question "should there be parity across desktop, web and
mobile" is closed as *no*. What a student needs across machines is the same account on every
desktop they use — laptop, office, home — and ruling 2 gives them that. §13's "mobile" stays
undecided and the business plan's "mobile port timing" row stays a hypothesis to revisit after the
pilot; nothing here builds toward either. Consequence: no engine port to a browser or a phone, no
device-pairing flow, and the engine stays on the device (ruling 3). The one door deliberately left
open: because the engine is one Rust crate, a server-run engine for an account with no desktop
remains possible later without undoing anything built now.

**Ruling 2 — the account is the source of truth for the vault.** §11 R4 (client-side encryption of
note bodies, "yes (default)") is **reversed**, and C3's precondition P1 is settled as its option (c):
the service holds each account's notes and journal **readable by the service**, encrypted at rest by
the platform, purged by `DELETE /account`. Quinn's words: privacy matters "as long as it remains
legal and doesn't break user trust", and a promise the product cannot keep across a student's own
machines is not trust. Each desktop keeps a plain-text **mirror** — the folder the app creates
(D9), on which the engine ranks with the machine unplugged; every write journals locally exactly as
today and syncs through the account; two desktops moving one field offline still surface an amend
card, never a silent merge (§5.5's clause, VISION). §3.1's vault row becomes *account (source of
truth) + device mirror*. What goes: the device sync key, the recovery code, the sync switch and its
own screen (C3's P2 screen), the key-generation machinery, "restore with your recovery code"
(restoring is signing in on a new desktop; the mirror fills from the account), and the folder
export — VISION commitment 2's "open the folder, copy it, and leave with it" is struck on Quinn's
word ("it just doesn't make sense to do that anymore"); `GET /account/export` stays as the
data-access right (§9). The local snapshot mirror (`backup.rs`) stays as it is. The published
privacy sentence — `site/privacy.html`'s "No note bodies" bullet and its three twins (the same
sentence at the top of that page, `site/index.html`, and the wizard's `PRIVACY` pinned by
`engine/tests/site.rs` and `app/tests/static_assets.rs`) — is rewritten to say that the service
stores the student's tasks and notes to keep their desktops in step, encrypted at rest and deleted
with the account; the lawyer packet (C1's P5 list) gets that delta. §9's categories are unchanged;
the data inventory gains "notes and journal".

**Ruling 3 — the engine stays on the device, fed and updated by the cloud.** D4 stands: ranking,
capacity, rendering, the journal and the scheduler run on the device and work offline, and today's
list exists with no connectivity because it is computed from the mirror. What the engine is
parameterised by moves to the cloud as data: promoted rules (already server-side, D6), the fetch
plans of ruling 4, and any ranking parameter or semester calendar that today lives in `config/`.
The engine refuses to run a slot without a valid entitlement past the 72-hour grace the app already
caches (a task of C3′ below; today only the app gates). The reason on the record, in Quinn's terms:
the attacker is a person repurposing the app's code to get its full utility without paying, or a
competitor shipping a free copy. With the fetch sequence, the parsers, the rules and every judgment
server-side and entitlement-gated, an orphaned binary ranks a hand-made folder and nothing else.
The engine is not moved to the cloud: there is no measurable load to take off a desktop (a rank is
milliseconds), and moving it would trade offline ranking for a cache without buying protection the
account dependencies do not already give.

**Ruling 4 — the relay fetch; D11 amended.** The standing rule holds: *credentials for the student's
own portals never leave the student's machine* (VISION), and the cloud never holds a portal
password. What moves to the cloud is the **fetch sequence** — the login flow, the URLs, the order —
which today lives in `engine/src/coursework.rs`, `zybooks.rs` and `vhl.rs`. Quinn's words: "we can
execute our fetch scripts (which will grow as we expand capabilities) without having to give the
client access". The device becomes a **credential-substituting HTTPS relay**, and the contract is:

- The cloud composes each request — method, URL, headers, body — with placeholders of the form
  `{{credential:<source>:username}}` and `{{credential:<source>:password}}`. The device substitutes
  from Credential Manager, sends the request from the student's machine with a per-source cookie
  jar, and returns the raw response (status, headers, body) to the cloud. The cloud parses (§4.3
  already put the parsers there) and composes the next step. A run is a short sequence of such
  steps inside one slot, driven by the device's scheduler, so nothing fetches while the laptop is
  closed — exactly as today.
- **Host allow-list per credential, enforced on the device.** A credential saved for a source is
  substituted only into an HTTPS request to that source's registered hosts (zyBooks:
  `*.zybooks.com`; VHL: `www.vhlcentral.com` and `m3a.vhlcentral.com`); any other request carrying
  a placeholder is refused by the device and reported as a run error. The list is a compiled-in
  table in the app, the way `SUPPORTED_RUNTIMES` pins runtimes — the one portal-specific thing the
  client keeps, because it is the guarantee that lets the privacy page say a password only ever
  goes to the site it was given for, and it holds even against our own servers.
- The device knows no login flow, no URL and no parser. Adding a portal or repairing one after a
  vendor changes its markup is a cloud change with no release and no user action; the frozen parsed
  references stay as the server parsers' oracles.
- Sessions: the device keeps each source's cookie jar between slots, so a portal is logged into once
  and re-authenticated only when the session expires; a login that fails becomes one card ("your
  zyBooks password no longer works"), never a retry loop.
- Raw pages are the student's data under ruling 2: received for the run, parsed, and not retained
  beyond it (the parsed rows are what persists; the policy says so in one sentence).
- `coursework-discover` — the wizard's course-mapping read — becomes a relayed cloud job over the
  same contract.
- The legal posture of D11 is unchanged: every request originates from the user's device, with the
  user's credentials, at the user's instruction; the vendor sees the student's own IP and session.

**Ruling 5 — sequence: all of it ships before the pilot.** *(amended 2026-09-29, ruling 10: C5 and two-desktop before Launch)* §12's order from here is: **C3′ — the
account vault** (sync without encryption on the paused branch's tables; the privacy sentences; the
export dropped; the entitlement check in the engine; git leaves the product; `ics_url` leaves the
vault) → **C5 — the relay fetch** (the contract above, replacing the on-device fetchers) → **C4 —
removal** (the local model runtime, as written) → the pilot. The paused `c3-sync` branch's Tasks 1–3
are kept where they fit (the two tables with plaintext columns, the row validators) and retired
where they do not (the envelope, the key, the vectors). Quinn's words: "I want what we've just
decided shipped before the pilot."

**Ruling 6 — what this amendment does not decide.** Web and mobile (parked, with the door of
ruling 1); a server-run engine (not needed while desktop only); the exact relay step protocol, the
per-source host table and the retention window for raw pages (C5's spec); the wording of the
privacy sentence (C3′'s task, read by Quinn and the lawyer before merge, as C3's P2 already
required).

**Markers.** D4, D9 and D11 in §1, §3.1's vault row, §4.3, §5.5, §11 R4, §12's C3 and C4 rows and
§13 carry *(amended 2026-09-17 — see the amendment at the end)*. `VISION.md`'s commitment 2 and its
"Mobile port timing" and "Sync" rows are amended in the same commit; `HANDOFF.md` §2–§4 record the
new stream order and close the parity question. Plans: `docs/plans/2026-09-14-c3-sync-plan.md` is
superseded by a C3′ plan written from this amendment, and C5 gets its own spec section and plan.

## Amendment 2026-09-29 — "What's next?": the product vision refocused (Quinn's rulings of 2026-09-29) — **SIGNED by Quinn, 2026-09-29**

Written from a vision interview with Quinn on 2026-09-29; `VISION.md` was rewritten from it the same
day and states the result. Rulings 10–13 were added the same day, after a review of the three work
sessions then in flight, so that the order of work, the human actor token, the grades session and the
repository's visibility are signed together with the vision instead of after it. As with the earlier amendments, the body of this
spec is not rewritten; this section is the correction of record, and plans argue from it once it is
signed.

1. **Desktop only, reaffirmed.** Ruling 1 of 2026-09-17 stands unchanged: Windows desktop, no web or
   mobile app, nothing building toward either.
2. **Nudges.** VISION's "toasts only for time-critical-and-at-the-desk" becomes: at most two nudges a
   day, each for a real risk (a deadline at risk at the current pace, a task repeatedly avoided), with
   quiet hours and a one-click snooze.
3. **Who started a change decides how it lands.** The student asked → act at once with undo. Knowlu
   noticed → propose and wait, showing who it came from and a summary of the context. An
   authoritative source changed → apply and list it. Anything another person can see stays a
   proposal. Knowlu never invents a due date. *(amended 2026-09-30: the backfill exception)*
   *Consequence for the registrar:* a registrar change is an authoritative-source change. The UA
   registrar (the commitment model's phase 3) applies it and lists it under "what changed"; it does
   not file change or end cards. The phase-3 spec
   (`docs/specs/2026-09-26-commitment-model-phase3-design.md`, its change- and end-card rows at
   :146-147) is revised to apply-and-list before its branch merges, in the Pilot. "Judge once" still
   holds: no source overwrites a field the journal shows the student set by hand; that change is
   filed as an amend card instead. "Set by hand" here is `journal::human_edited`: an `op: set` by the
   human actor after the note exists, not the `create` that confirmed it. (p3 confirms registrar
   rows as the human actor, so under `human_set` every registrar field would read as hand-set and no
   registrar change would ever apply.)
4. **The calendar.** Knowlu's own in-app calendar is the complete picture. Later, Knowlu writes a
   dedicated "Knowlu" calendar inside the student's Google or Outlook account and never edits their
   other calendars. Until that piece is specced, the commitment model's Q3 (Google Calendar stays
   `calendar.readonly`) and C9 (no write-back) stand.
5. **Syllabi are read for the student**, at onboarding and each term: class meetings, exam and quiz
   dates, assignment due dates, grade weights and scale, office hours, and the late-work, makeup and
   attendance policies (shown, and the late-work rule proposed as a change to the course note).
   Knowlu looks for each course's syllabus in the LMS first; where it finds none, it offers the
   school's syllabus system, where one is curated, or the student's own file or pasted text. Meetings
   are proposed as commitments, dates as tasks and exams, weights and scale as a change to the course
   note; office hours are shown, not proposed; the student confirms everything else. This amends the
   commitment model's Q2 ('login-only… typing is a last resort') to 'sign-ins and syllabi'; typing
   class times stays the last resort. *(amended 2026-10-19, syllabus spec rulings 1 and 2, the spec
   signed by Quinn 2026-10-19; applied by Quinn's delegated go, 2026-10-20 (session-5 ledger); the
   policies by the spec's Q34 and Q35, ruled by Quinn 2026-10-19)*
6. **Audience:** undergraduates first; graduate students are served by the same product.
7. **Grades and GPA** join the product: per-course rings, a term GPA with an uncertainty band, a
   projected cumulative GPA on request; read from the LMS grade page and homework platforms on the
   device and from the syllabus; deterministic maths; never in telemetry; hideable.
8. **The assistant and quick capture** join the product: fixed flows on the smallest model each
   passes its evaluation with, preview cards for every assistant change, planning advice and short
   study tips but never the work itself; a global hotkey that captures a task at once and asks for
   what is missing later. VISION commitment 3 (the AI never writes what the student sends) is
   unchanged.
9. **The MVP** is the founder's quinn-ops feature set plus grades from Blackboard and email by email forwarding to Knowlu *(amended 2026-09-30, email forwarding to Knowlu)*; everything else is phased after it (`VISION.md`, "Build order").
10. **Stages, from here; ruling 5 of 2026-09-17 amended.** Quinn ruled the MVP-first order in
    principle on 2026-09-29; this ruling formalises it. The order of work is named by what the
    student gets, in four stages: **MVP → Pilot → Launch → Beyond**. A stage's exit holds before the
    next begins; Beyond has no stage-wide gate. The C-series closes at C3′ and stays as history: no
    C-number is issued again and none is renumbered.
    - **MVP:** quinn-ops parity plus grades from Blackboard (item 9), proven on a founder-owned
      scratch profile and test account on staging, with no second person *(amended 2026-10-18: then
      given to friends to test free, and it gains five of the Pilot's items; see the amendment at the
      end)*. It holds commitment-model
      phases 1–2, M1 grades, Gmail connect in the app, email by the forwarding (the receiver, automatic setup for school Microsoft 365 and personal Gmail, backfill to the term's start, the canary and "source went quiet" for forwarded mailboxes, and the saved sign-in's reconcile and recover) *(amended 2026-09-30, email forwarding to Knowlu)*, events (required events enter the plan as a one-off commitment; accept and decline) *(amended 2026-09-29, events spec Q1: enter the plan as
      a one-off commitment, signed by Quinn)*, body and profile editing, each small parity item done or cut, and UA's university-policy read (ruling 12) *(suspended until 20 paying users: Amendment 2026-09-30, A13)*. *Exit:* the parity audit re-run shows no open row; ~~Quinn has recorded UA's read;~~ the founder's grades proof has passed through the app's real gate on a dev build ~~from the proof branch that carries UA's date~~ (Quinn is a UA student and the MVP's only user; ruling 12's date-and-bump rule); the founder's forwarding proof (the email spec's §12.6) has passed on a dev build against staging *(amended 2026-09-30, email forwarding to Knowlu)*; and Quinn says "MVP reached". Exit does not need UA's date on main. ~~The MVP's grades proof therefore waits on Quinn recording UA's read.~~ *(suspended until 20 paying users: Amendment 2026-09-30, A13)*
    - **Pilot:** a few undergraduates other than the founder, on the released app, one computer
      each, needing nothing from anyone. *(amended 2026-10-18: production parity, the interim privacy
      bump #1 with the re-consent screen, the UA registrar, runtime removal and the 402 and "source
      went quiet" issues are built in the MVP; the lawyer read stays here; see the amendment at the
      end)* It holds production parity (HANDOFF §4 less the two-desktop
      proof); v0.1.1 built by CI; privacy bump #1 with one lawyer read and the re-consent screen
      (R-PS-4); the UA registrar (commitment phase 3, item 3's consequence); removal of the local
      model runtime (`runtime.rs`, `inference.rs`, `SUPPORTED_RUNTIMES`, the wizard offer); the OpenRouter 402 and Gmail's "source went quiet" shown as issues (email forwarding's is the MVP's) *(amended 2026-09-30, email forwarding to Knowlu)*; `calendar.readonly` verification
      submitted; the university-policy read for each pilot student's university other than UA, whose read is done at MVP exit (ruling 12) *(suspended until 20 paying users: Amendment 2026-09-30, A13)*. *Entry:* Quinn sets the number of students and
      their universities, the length, a measure drawn from VISION's successes 1, 2, 5 and 6, and
      whether pilot students pay *(amended 2026-10-16b: the 30 pilot students do not pay; students outside the pilot may buy Knowlu from its start; see the amendment at the end)*; if they do,
      VISION's gate "a lawyer before the first non-founder paid sign-up" moves from Launch to Pilot
      entry. *Gate (reworded 2026-10-18; the text in force is the amendment at the end):* no non-founder account exists before these ship: the re-consent screen (R-PS-4);
      privacy bump #1 (`PRIVACY_VERSION` moved, with the page naming ruling 12's session and the
      grades the account holds, after its lawyer read); and item 11. And no pilot student uses ruling 12's kept Blackboard session before the policy read for that student's own university is done; a student whose university's read is not done joins without grades from Blackboard. The app enforces this half (ruling 12): Connect is offered, and a capture runs, only where the curated campus row records the read. *(suspended until 20 paying users: Amendment 2026-09-30, A13)*
    - **Launch:** any US undergraduate can pay $9.99 and use more than one desktop. It holds C5, the
      relay fetch (its pre-flight re-run first); the two-desktop stream's Plans 1–3 and its
      two-computer proof; privacy bump #2; `gmail.readonly` verification and CASA (or Quinn accepts
      the 100-user cap); lawyer sign-off (unless it moved to Pilot entry), each university-policy read not already done in the MVP or the Pilot (UK's, unless a pilot student is at UK) *(suspended until 20 paying users: Amendment 2026-09-30, A13)*, tax
      registration, code signing and the private-repository decision (ruling 13).
    - **Beyond:** each VISION phase that makes the morning answer better. Per feature: a signed
      spec, a plan, a review, a merge and a live proof.

    This amends ruling 5 of 2026-09-17 ("all of it ships before the pilot … C3′ → C5 → C4 → the
    pilot"): C5 and the two-desktop stream, with its proof, move from before the pilot to before
    Launch. C4 is not a phase any more; its rows are spread across the stages above (Gmail connect
    to the MVP; runtime removal, re-consent, 402 and "source went quiet" to the Pilot *(amended
    2026-10-18: on to the MVP)*; the
    telemetry (c) toggle, the widening checklist (less the policy reads done in the MVP and the
    Pilot, ruling 12) and the functions domain to Launch; the Calendar-API origin split to
    Beyond). HANDOFF §4's step (5) two-desktop proof moves to Launch. The instruction
    of 2026-09-26, "reach the beginning of C4", is superseded. *Why:* three orderings coexisted
    (ruling 5, HANDOFF §3 and VISION's Build order), the one every session resumes from had no MVP,
    and C4 held MVP and Pilot work behind C5 and two-desktop. *What it costs:* during the pilot a
    portal markup change is repaired by a 0.1.x release through CI, not a cloud deploy. The relay's
    benefit of keeping fetch scripts off the client (ruling 4) does not exist while the repository
    is public. Its other threat, a repurposed copy, does not arise with a few known students on one
    computer each.
11. **The human actor is not a name (CLAUDE.md rule 1).** Today every human write in every vault
    carries the actor `quinn`, and the app scaffolds every new student's first task with
    `created_by: quinn` and `effort_source: quinn`. A second student works, because `quinn` is in
    effect the human token, but the founder's name is written into every student's vault. From
    here, a vault the app creates writes a neutral human token, **`student`**, everywhere it wrote
    `quinn`; this includes the CLI's `--actor`, `--opened-by` and `--closed-by` defaults for that
    vault. Every comparison against the human actor, in the engine, the app and the cloud, treats
    `quinn` and `student` as the same human actor **forever**. The known sites (report D5; line
    numbers at origin/main 86a1482 unless a branch is named): `journal.rs` `actor_rank` (:113),
    `human_set` (:274) and `human_edited` (p2-commitments :292); `surface.rs` :1415 ("me") and :1645
    ("you"); the writers `passes.rs` :293 and :332 and `reconcile.rs` :133; the app's `commands.rs`
    :156, :244, :248 and :285 and `scaffold.rs` :736 and :740; the engine `main.rs` CLI defaults
    (:171, :182, :193, :258, :273, and p3-registrar's :91). The cloud's keep rule (`not like
    'agent:%'`) and `provenance::is_agent` already read both as human. No existing journal line or
    note is rewritten. A vault created before this change keeps writing `quinn`, so every existing
    vault and every frozen reference stays byte-identical. *Where the token is recorded:* a new
    `config/actor.yaml`, one line `human_actor: student`, written once when the vault is created and
    never rewritten; an absent file means `quinn`. The file sits in the student's vault and can be
    edited by hand, so its reader accepts only `student` or `quinn`. Any other value (a name, or
    one starting `agent:`, which `provenance::is_agent` would read as an agent) is a named error,
    and no human write proceeds until the file is fixed; a test pins both the accepted values and
    the refusal. A restore into the wizard's vault on a new desktop (C3′) decides the token before
    the wizard writes `actor.yaml` or any human record: the token the account's journal already
    carries (`quinn` if any human record there is `quinn`; with no human record, `student`), never
    a new one. So the file is written once and never rewritten, and one account writes one token.
    The token is one constant (`journal::HUMAN_ACTOR`), the legacy spelling is one other, and a test
    fails on the exact literal `"quinn"` in non-test code outside `journal::HUMAN_ACTOR` and the
    legacy constant (`profiles::migrate_flat_layout`'s `quinn-ops` literal is a different string
    and stays). This is contract-list work (contract-engineer at xhigh, reviewed before merge), done
    in Integrate.
12. **A named exception to §11a's "keep nothing": the grades session (the grades spec's ruling
    G1).** *(suspended 2026-09-30 until 20 paying users, for the Blackboard session and the saved mail sign-in alike: Amendment 2026-09-30, A13; wherever this ruling says a read, a date or a proof branch is needed before grades are offered or proved, that need is suspended with it)* §11a's first ruling (2026-09-09) discards the sign-in window's session data after
    capture. For grades from Blackboard only, Knowlu keeps a Blackboard browser session on the
    device, so grades refresh every slot without a sign-in until the school's SSO session expires.
    Its bounds: one persisted WebView2 profile per Knowlu profile, under the app's data folder
    (`state::app_data_root()`), never in the vault, never synced and never sent anywhere; Windows
    encrypts it for the Windows account (DPAPI); no password is kept, only the session the
    student's own sign-in created; *Forget Blackboard sign-in* deletes it; the calendar-link and
    course-list captures keep their discard-everything window unchanged; the registrar never shares
    this profile. *Disclosure:* the privacy page names it and the grades the account holds (grades
    spec §11) in privacy bump #1, with one lawyer read. M1 drafts those sentences in the grades
    spec's §11, never in `site/privacy.html`; the page's text, its Effective date and
    `PRIVACY_VERSION` then move together in one PR (as `app/src/account.rs:21-23` requires), and
    that PR ships no later than the first release that records a `policy_read` date. No release is tagged from a `main` that carries M1's code with the gate suspended until privacy bump #1 has merged, because with the gate suspended it offers grades at every curated Blackboard school. *The
    date-and-bump rule:* M1 adds a test that fails when any curated campus row carries a
    `policy_read` date while `PRIVACY_VERSION` is older than privacy bump #1, the version whose page
    discloses the kept session and the grades the account holds, so a school's date reaches main
    only in the same PR as bump #1 or after it; the founder's MVP grades proof runs on a dev build of `main` with the gate suspended (dev build, scratch profile); no proof branch and no `policy_read` date are needed. *Policy read:* this
    also amends §11a's grades row of 2026-09-09 ("Not designed … it waits on the policy read"):
    grades are designed and built in the MVP before any university-policy read, and UA's read waits, with every other school's, for the review at 20 paying users (the promise below). Quinn is a UA student and the MVP's only user, so the founder's grades proof runs through the suspended gate on a dev build of `main`; the MVP's grades proof waits on no read. The promise, suspended: **until Knowlu has 20 paying users, Knowlu's released app offers and uses the session at every school without a recorded read, as it does the saved mail sign-in (the email spec's D15).** The reads (UA's at MVP exit, each pilot student's university in the Pilot, Launch's widening checklist) wait for the review below. The gate stays mechanical, not operational, and no build skips it: the predicate in `app/src/grades.rs` stays the one place that decides, and one constant there, `POLICY_READ_GATE`, reads `Suspended`, the same in every build (no `cfg`, feature or environment variable). While it does, the predicate is true for every curated campus row whose `lms_kind` is `blackboard`, dated or not, and still never at an uncurated school through a typed address. The strip's status, Connect, a manual refresh and the scheduler all still check it; an uncurated Blackboard school still refuses with the same named reason, and the slot records `grades (skipped: not available at your school yet)` at exit 0. The `policy_read` field and the date-and-bump test stay. *Review trigger (set 2026-09-30):* when Knowlu has its 20th paying account (an `active` paid subscription; `trialing` and founder-owned test accounts are not counted), Quinn rules again before the next release: restore the gate (`POLICY_READ_GATE` back to `Enforced`, with a read recorded for each school whose students use either session) or keep it suspended with a new trigger. UK's read, unless a pilot student is at UK, stays in
    Launch's widening checklist, which also decides how the reads cover every university Launch
    opens to.
    *What it costs:* one test in M1, and any school's `policy_read` date still waits on privacy bump #1 to reach main (the date-and-bump test). The MVP's grades proof waits on no read, and the MVP's exit does not depend on what UA's policy says. If a read taken after the review finds that a school's policy forbids a persisted SSO session, Quinn rules again on grades at that school. The standing rule is unchanged: Knowlu never
    asks for campus SSO credentials. Precedent: ruling 4 of 2026-09-17 already keeps each portal's cookie jar
    on the device between slots.
13. **The repository is public (Quinn, 2026-09-29).** §10's "Making the code public" row and R7 said
    the fixture vaults are replaced with synthetic ones before any public release. The repository
    has been public since 2026-09-29 without that. The fixtures and the history carry the founder's
    real coursework titles and a few personal paths; that is accepted. No secret is in the pushed
    history (scanned 2026-09-29; the one token is the production anon key, public by design). The
    fixtures are not replaced for now. Whether the repository returns to private is decided at
    Launch (ruling 10), and while it is public no self-hosted runner is registered. *What it
    costs:* what is already public stays public, because clones keep the history; and the relay's
    benefit of keeping fetch scripts off the client (ruling 4) is gone while it is public.

**Markers.** Added in the signing commit:
- §11a's first row (the LMS calendar link) gains *(one exception: Amendment 2026-09-29, ruling 12)*.
- §11a's grades row of 2026-09-09 (`cloud-design:359`) gains *(amended 2026-09-29, rulings 7 and 12:
  designed and built before the policy read, UA's read at MVP exit; the released app never offers or
  uses the kept session at a school without a recorded read)*.
- §10's "Making the code public" row (`:323`) and §11's R7 (`:345`) gain *(amended 2026-09-29,
  ruling 13: public since 2026-09-29, fixtures not replaced)*.
- Ruling 5 of 2026-09-17 gains *(amended 2026-09-29, ruling 10: C5 and two-desktop before Launch)*.
- §12's C3 row (its "C3′ → C5 → C4 → the pilot" clause) and C4 row gain *(amended 2026-09-29,
  ruling 10)*.
- §13's "reading grades from the student's signed-in LMS session" gains *(decided: Amendment
  2026-09-29, rulings 7 and 12; the grades spec)*.
- In the same commit: `VISION.md`'s fixes (`vision-fixes.md` in this packet, Fix 1 in its
  once-signed text) and the grades spec's edits 3–5 (`grades-spec-defaults.md`).

Later, and not part of the signing commit: HANDOFF §3–§4 are rewritten from ruling 10 (drafted by the
planner, reviewed by the reviewer); CLAUDE.md's "stay until C4" becomes "stay until the Pilot's
runtime-removal lane" in the #18 merge; the phase-3 spec is revised when p3 resumes (apply-and-list,
tested by `human_edited`); START-HERE v2 §2's MVP row takes UA's policy read as an exit condition,
and its Pilot row takes ruling 10's gate and entry as written here (privacy bump #1, the policy read
for each other pilot student's university, and whether pilot students pay).

---

## Amendment 2026-09-30 — email forwarding to Knowlu (Quinn's rulings of 2026-09-30) — **SIGNED by Quinn, 2026-09-30**

Authority: `docs/specs/2026-09-30-email-forwarding-design.md` §10 (items A1–A13), signed the same day. As with the earlier amendments, the body of this spec is not rewritten; the markers above point here.

> **Email has two paths (Quinn's rulings of 2026-09-30).** (1) **Email forwarding to Knowlu:** each connected mailbox
> forwards everything to a private Knowlu address; AWS SES receives it, S3 holds it until it is read
> (its one-day rule removes anything left within about two days), and our service screens it, extracts
> claims and queues them; it never rejects mail at the door for SPF, DKIM or DMARC. Knowlu sets the
> forwarding up itself in a sign-in window the student sees only to sign in, for school Microsoft 365
> and personal Gmail, with guided steps for every other case; it backfills to the term's start,
> applies that backfill and lists it with Undo (proposing only what conflicts), proposes every change
> and new item after setup, and watches each mailbox with a canary. Mail cards, notices and applied
> changes name their sender and date, unlike Gmail cards in the MVP (the Gmail spec's D15). (2) **Gmail
> OAuth** stays the direct path for testers, and for everyone after CASA; a Gmail address with an
> active forwarding is read by email forwarding to Knowlu only. **A second named exception to §11a's "keep nothing"**
> joins ruling 12's: a saved mail sign-in, one WebView2 profile per connected mailbox under the app's
> data folder, never in the vault, never synced, never sent, its cookies DPAPI-encrypted, no password
> kept; **on by default for everyone, at every school, with no university-policy read until Knowlu
> has 20 paying users (A13)**, with a switch in Settings; used only to reconcile, recover and re-enable
> forwarding (re-enabled automatically and then announced, never for a mailbox the student turned off
> in Knowlu's Settings); deleted when switched off, on that mailbox's Disconnect, on Knowlu sign-out
> and on account deletion; named on the privacy page in bump #1. Ruling 10's MVP gains email by the
> forwarding, including its own "source went quiet", and its exit gains email forwarding's live proof. No
> release carries it before privacy bump #1.

**Ruling 12 of Amendment 2026-09-29 is suspended until 20 paying users (A13).** Quinn (2026-09-30): "change both to allow. We'll keep the school sign-in and mail sign-in for now. Once we have 20 paying users, we'll come back to this." The five passages of ruling 12 and the passages of ruling 10 and §11a's grades row that depend on it carry the marker; the text above shows the replacements in place. The grades spec's §4 and proof lines and VISION's pilot paragraph carry the same ruling.

## Amendment 2026-10-16 — the price: a 6-month term and a Pell price (Quinn's rulings of 2026-10-16) — **SIGNED by Quinn, 2026-10-16**

Authority: Quinn's rulings in the Levitetz seed grant session of 2026-10-16, recorded in §3b of the
funding note (`2026-09-29-funding-and-seed-grant.md`; the margin check is there). That note is a private
note, kept off the repository because it holds personal details. The signature's record in the
repository is `HANDOFF.md` §2's paragraph "The two signed edits of 2026-10-16", which names this
amendment. As with the earlier amendments, the body of this spec is not rewritten; the markers on D2
and R3 point here.

> **The price (Quinn's rulings of 2026-10-16).** (1) **$9.99 a month stays.** (2) **The academic-year
> price ($69.99) is replaced by a 6-month term at $39.99**, renewing every 6 months until cancelled;
> kept at 6 months rather than a semester for simplicity. (3) **Pell Grant recipients pay 75% less:
> $2.49 a month or $9.99 a term** ("Pell students pay for a whole term what everyone else pays for a
> month"). It is a price, not a free tier: D2's "no free tier" and "one edition" stand. (4) **Eligibility
> is proved by uploading the Pell award letter**, checked once a year. (5) **Prices stay out of grant
> applications**; the Levitetz Q20 carries the Pell sentence without numbers. The 7-day trial (R2)
> and the June–August pause stand; the pause stays monthly-only, as R3's billing job already rules
> for the academic-year plan, because a term already prices its months in.

**The margin check behind (3).** At a conservative $0.60 per student per month to serve plus Stripe's
2.9% + $0.30, the Pell monthly price keeps about 61% and the Pell term about 58% (the 50% line is
about $1.91 and $8.28). If the real cost doubles, the Pell term falls to about 14%; the pilot measures
the real cost, and the Pell term price is revisited if it runs above about $0.80.

**Open, decided before the Pell price ships:** what Knowlu keeps from the award letter. The
recommendation is to keep only "verified through" and the award year, deleting the letter once it is
checked; whatever is kept is named on the privacy page first.

**Consequences (not done by this amendment).** Every surface that names $69.99 or an academic-year
plan changes to the term before the next release: `site/index.html`, `site/terms.html` (a terms
change), the app's subscribe step (`app/static/index.html`, `console.js`), `billing-checkout`'s
`academic_year` plan and Stripe price, `billing-jobs`' `priceOf` and its yearly reminder, and their
tests. The Pell price is new work: a spec for the upload, the check, the Stripe prices and the
annual re-check.

## Amendment 2026-10-16b — the quiet release during the pilot (Quinn's rulings of 2026-10-16) — **SIGNED by Quinn, 2026-10-16**

Authority: Quinn's rulings in the Levitetz seed grant session of 2026-10-16, recorded in §3b of the
funding note (`2026-09-29-funding-and-seed-grant.md`), a private note kept off the repository because it
holds personal details. The signature's record in the repository is `HANDOFF.md` §2's paragraph "The
two signed edits of 2026-10-16", which names this amendment. It amends ruling 10's stage order
(Amendment 2026-09-29) without rewriting it; the marker on the Pilot's entry points here.

> **Paying students before Launch (Quinn's rulings of 2026-10-16).** (1) **The pilot is about 30
> students, and they do not pay.** This answers the Pilot entry's "whether pilot students pay". (2)
> **From the pilot's start (spring 2027), students outside the pilot may buy Knowlu at a discounted
> price**, without an announcement: a quiet release to build funds and early users. (3) **The official
> launch is fall 2027.** Launch's "for the student" line ("any US undergraduate can pay $9.99 and use
> Knowlu on more than one desktop") and its holdings are otherwise unchanged; until Launch, a paying
> student outside the pilot gets what a pilot student gets: the released app, one computer.
> Quinn (2026-10-16): "if we have a working product, why not silently release it and build some
> funds and fans so we can do a big official launch for the Fall?"

**Gate: no one outside the pilot is charged before these are done.** This is the Launch work that
paying strangers make due early; the rest of Launch stays where it is.
- Everything the Pilot's own gate requires (the re-consent screen, privacy bump #1 after its lawyer
  read, item 11).
- **VISION's "a lawyer before the first non-founder paid sign-up" moves here**, to the first outside
  sign-up: the lawyer reads the terms as well as the privacy page.
- Kentucky sales-tax registration; Stripe in live mode; the installer signed (Azure, §4); the
  terms (`site/terms.html`) carrying the Amendment 2026-10-16 prices.
- The 100-user cap on `gmail.readonly` before verification is accepted for the quiet release;
  students past it use email forwarding.
- A13's trigger is unchanged and may now arrive during the pilot: at the 20th paying user, the
  founder rules on the university-policy reads again.

**Open, decided before the first outside sign-up (Quinn's call):**
- **The discounted price** (the amount, and whether it ends at the official launch). The Pell
  price of Amendment 2026-10-16 applies on top or instead, to be stated.
- **An LLC.** The 2026-09-29 ruling was to hold off until something requires one; charging
  strangers is that point (personal liability, and the terms need a named seller). Recommended:
  form it before the first outside charge.
- **A cap on outside sign-ups during the pilot.** Recommended: about 50, so support for strangers
  does not crowd out the pilot.

## Amendment 2026-10-19 — privacy bump #1 is L4's interim bump (Quinn's ruling of 2026-10-19) — **SIGNED by Quinn, 2026-10-19**

> **L4's interim privacy bump is "privacy bump #1"** (Quinn, 2026-10-19; the session-5 ledger,
> `.superpowers/sdd/2026-10-18-session-5/progress.md`). It carries the sentences the signed Gmail
> connect (§6, Q8), email forwarding (§7, D18), M2 editing (§5) and grades (§11) specs assign to bump
> #1, without a lawyer read. The lawyer read stays a before-Pilot item.

This records one part of the 2026-10-18 rulings (`HANDOFF.md` §4, "Sign Amendment 2026-10-18").
The rest of them (ruling 10's Gate reworded, and the items moved into the MVP) is Amendment
2026-10-18, below. The body above and the four specs are not rewritten.

## Amendment 2026-10-18 — the friends' MVP: ruling 10's Gate reworded, five Pilot items built in the MVP (Quinn's rulings of 2026-10-18) — **SIGNED by Quinn's delegated go, 2026-10-20 (session-5 ledger)**

**Authority.** Quinn's rulings of 2026-10-18, made in the MVP planning sitting. Each is a dated
"QUINN RULING (MVP planning)" row of 2026-10-18 in `.superpowers/sdd/2026-09-30-email-forwarding/progress.md`.
They are gathered in §1 of the session-5 start-here file
(`.superpowers/handoffs/2026-10-18-START-HERE-session-5-mvp.md`), and `HANDOFF.md` §2–§3 applied them
the same day. **The signature** is Quinn's standing go of 2026-10-20, 19:35Z, quoted in full: "whatever
you need my permission for, go for it". It is the RULING row of 2026-10-20 in
`.superpowers/sdd/2026-10-18-session-5/progress.md`, and it covers every item held for Quinn's word in
session 5. This amendment was one of those items (`HANDOFF.md` §4, "Sign Amendment 2026-10-18"). So
the signature is the controller's, under that go; it is not Quinn's own words. Every ruling below is
Quinn's, quoted from its row, and the amendment adds none, except one: the `VISION.md` wording under
"Ruled under the delegated go", below, which is the recommended option taken under the same go and is
marked as such. As with the earlier amendments, the body
of this spec is not rewritten. The markers on ruling 10's MVP and Pilot entries, its *Gate* and its
C4 paragraph point here.

> **The friends' MVP (Quinn's rulings of 2026-10-18).**
> (1) **The finish line.** Quinn: "I just need an MVP that I can give to friends for testing. The time
> between MVP and pilot will be spent getting it to v1." The row: "an MVP Quinn can give to friends
> for testing: wave-1 features merged, production parity, a CI-built release installed and updating".
> (2) **Friends get the app free:** "no purchase; Quinn pays their usage (comp entitlement)".
> (3) **The lawyer read is "a before-Pilot concern, not a now concern"**: "First, let's just get this
> working and up."
> (4) **An honest privacy page now:** `site/privacy.html` says what the app does today,
> `PRIVACY_VERSION` moves so testers accept it, and the re-consent screen is built now, so that the
> lawyer-read version re-prompts everyone before the Pilot.
> (5) **The MVP scope extras:** "runtime removal (ruling 10), named issues for OpenRouter 402 / Gmail
> source-went-quiet, and a tester list + usage view (comp a named friend, see per-tester usage/cost on
> prod)".
> (6) **Friends get an unsigned CI release** (a SmartScreen click-through). Azure Trusted Signing
> waits for the paid release.

**What changes in ruling 10.**

*The MVP.* It is still proven first on a founder-owned scratch profile and test account on staging.
It is then given to friends: non-founder accounts that test it free, under a comp entitlement Quinn
pays for (rulings (1) and (2)). From the Pilot's list it gains five items:
- **production parity** (`HANDOFF.md` §4's checklist, less the two-desktop proof; lane L9), from
  ruling (1);
- **privacy bump #1 as L4's interim bump**, with no lawyer read (Amendment 2026-10-19), **and the
  re-consent screen** (R-PS-4; lane L4), from rulings (3) and (4);
- **removal of the local model runtime** (lane L6), from ruling (5);
- **the OpenRouter 402 and Gmail's "source went quiet" shown as issues** (lane L7), from ruling (5);
- **the UA registrar** (commitment phase 3; lane L5a). This one follows from a separate ruling of the
  same day: PR #19 "MERGE BEFORE L5" (the RULING row of 2026-10-18 in the session-5 ledger), and L5,
  the syllabus lane, is a wave-1 lane. `HANDOFF.md` §2's L5a row records that the friends' release
  carries the registrar button only if B9's live proof passes before L10's tag and L4's page carries
  the registrar sentence.

It also gains two items that no stage held before: the testers' comp entitlement with a per-tester
usage and cost view (lane L8, `docs/specs/2026-10-18-friends-testers-design.md`), from ruling (5);
and an unsigned CI release for friends that installs and updates (lane L10), from rulings (1) and
(6). These rulings do not reword the MVP's *Exit*; that is an open question, below.

*The Pilot.* The rest of its list stands as written, and **the lawyer read of bump #1 stays in it**:
the lawyer-read version re-prompts every tester before the first Pilot student (rulings (3) and (4)).

*The Gate*, in force from 2026-10-18 in place of ruling 10's:

> No non-founder account exists before these have shipped: the re-consent screen (R-PS-4); privacy
> bump #1 as L4's interim bump, which moves `PRIVACY_VERSION` and whose page says what the app does
> today, including ruling 12's kept session and the grades the account holds, with no lawyer read
> (Amendment 2026-10-19); and item 11 (done in Integrate). Friends are non-founder accounts, so the
> Gate holds for them. The **lawyer-read version** of bump #1 gates the *Pilot*, not the friends'
> release: it re-prompts every tester before the first Pilot student. And no pilot student uses
> ruling 12's kept Blackboard session before the policy read for that student's own university is
> done *(suspended until 20 paying users: Amendment 2026-09-30, A13)*.

Recorded with the Gate, as an operating condition that `HANDOFF.md` already holds rather than as a new
ruling: the secrets exposed in chat (the prod database password, the live Resend key and the
OpenRouter key) are rolled before the first friend's account. This is `HANDOFF.md` §4's key-roll row,
from the start-here file's §2 ("roll it before friends"). It is consistent with Quinn's ruling of
2026-10-18 that prod access runs at L9 "as one ordered checklist (aws login, key rolls in dashboards,
secrets pasted straight into Supabase/GitHub pages, never chat ...)" (the session-5 ledger), and L9
runs before any friend's grant. Friends do not pay, so VISION's "a lawyer before the first non-founder
paid sign-up" is untouched. Amendment 2026-10-16b made that line the quiet release's first outside
sign-up.

*The C4 paragraph.* Runtime removal, re-consent, the 402 and "source went quiet" move on from the
Pilot to the MVP.

**Consequences (not done by this amendment, except the `VISION.md` wording, applied with it).**
- **`VISION.md` disagreed with this amendment in three places.** Its Build order said the MVP is
  "proven on the founder's own scratch profile before anyone else uses it". Its pilot paragraph said
  "It adds the registrar where the school offers it", though the UA registrar (L5a) is now built in
  the MVP, and "No one else signs up before the privacy page names … a lawyer has read it". The same
  paragraph's "a few undergraduates" also disagreed with Amendment 2026-10-16b's "about 30 students"
  and is brought into line in the same edit. Changing VISION needs
  quoted replacement text. That text is under "Ruled under the delegated go", below, and is applied to
  `VISION.md` word for word with the marker it names. **This rule is not retroactive.** VISION's two
  markers of 2026-10-16 (the price line, Amendment 2026-10-16; the pilot paragraph's quiet-release
  sentence, Amendment 2026-10-16b) predate it, and neither amendment quotes VISION text. Each is carried
  by its own signed edit, recorded in `HANDOFF.md` §2's paragraph "The two signed edits of 2026-10-16".
- **`CLAUDE.md`:** L6's merge changed its runtime lines (PR #50, Quinn-delegated, 2026-10-20).
  `CLAUDE.md` carries no Gate text, so no other line of it follows from this amendment.
- **`HANDOFF.md`:** §3's *Gate* and MVP paragraphs have carried these rulings since 2026-10-18. Its §4
  row "Sign Amendment 2026-10-18" is closed with a pointer here.

**Ruled under the delegated go: the `VISION.md` wording** (the recommended option, taken under Quinn's
delegated go, 2026-10-20 (session-5 ledger); it was this amendment's third open item). The
replacements say what rulings (1) to (4), the UA registrar's move into the MVP above, Amendment
2026-10-19, Amendment 2026-10-16b's pilot size and the *Gate* above already hold, and nothing more.
The neutral `student` token sentence stays as it was. VISION names no school, so the registrar
sentence says "the first school Knowlu supports" rather than UA. Only these sentences change:

1. VISION's pointer to this spec (its opening paragraph). It was "the latest, of 2026-09-29, signed
   2026-09-29" and becomes the following, with no marker, since it is the pointer itself:
   > the latest signed, Amendment 2026-10-18, signed 2026-10-20 by Quinn's delegated go
2. The Build order's MVP sentence. Its ending was "proven on the founder's own scratch profile before
   anyone else uses it:" and the sentence becomes:
   > **The MVP is everything the founder's own system (quinn-ops) did, plus grades from Blackboard,**
   > proven first on the founder's own scratch profile, then given to friends, who test it free on a
   > comp grant the founder pays for *(amended 2026-10-20, the cloud design's Amendment 2026-10-18,
   > signed by Quinn's delegated go)*:
3. The pilot paragraph's first two sentences. They were "**The pilot** is a few undergraduates other
   than the founder, on the released app, one computer each, needing nothing from anyone. It adds the
   registrar where the school offers it (the commitment model's phase 3)." They become:
   > **The pilot** is about 30 undergraduates other than the founder, on the released app, one computer
   > each, needing nothing from anyone. The registrar is built in the MVP for the first school Knowlu
   > supports; the pilot adds it at other schools that offer it (the commitment model's phase 3).
   > *(amended 2026-10-20: the size is the cloud design's Amendment 2026-10-16b, signed by Quinn; the
   > registrar is its Amendment 2026-10-18; worded under Quinn's delegated go)*
4. The pilot paragraph's gate sentence, from "No one else signs up" to "(the full gate: the cloud
   design's ruling 10)." It becomes:
   > No one else signs up, friends included, before the privacy page names the kept Blackboard
   > sign-in, the saved mail sign-in and the grades the account holds, the re-consent a second account
   > needs is in the app, and a new vault records its student with the neutral token `student` rather
   > than the founder's name (the full gate: the cloud design's ruling 10, as its Amendment 2026-10-18
   > rewords it). For friends that page is an interim one that no lawyer has read (privacy bump #1, the
   > cloud design's Amendment 2026-10-19); a lawyer reads it before the first pilot student, and the
   > version the lawyer read asks every tester to accept it again. *(amended 2026-10-20, the cloud
   > design's Amendment 2026-10-18, signed by Quinn's delegated go)*

The rest of the pilot paragraph (the A13 sentence and the quiet-release sentence of Amendment
2026-10-16b) is unchanged.

**Open, Quinn's call (none of these is ruled anywhere on record):**
- Whether the MVP's *Exit* gains ruling (1)'s finish line, or stays as ruling 10 wrote it (the parity
  audit, the founder's grades and forwarding proofs, and "MVP reached").
- Whether L10's friends' releases satisfy the Pilot's "v0.1.1 built by CI" item.
- The VISION wording that places the syllabus read (L5) in a stage: VISION's Build order names it in none; left for a later amendment.
- The registrar at schools other than the first: VISION's pilot paragraph says the pilot adds it, but ruling 10's Pilot list has no registrar item once the UA registrar moved to the MVP; a later amendment adds the line before Pilot planning.

## Amendment 2026-11-10 — the price: $12.99 every 4 weeks, $84.37 a year, a 50% Pell price, a 14-day trial, money back on the year, a gift year (Quinn's rulings of 2026-11-10) — **SIGNED by Quinn, 2026-11-11**

Authority: Quinn's rulings in the session of 2026-11-10, made after three research reports (what students
will pay; the smallest Pell discount that draws Pell students in; whether some price endings sell
better). The reports are session notes, not in the repository; the reasons this amendment relies on are
stated below. This text answers the round-1 and round-2 reviews
(`docs/reports/2026-11-10-price-amendment-review-r1.md`, `-r2.md`). Quinn ruled the yearly price, (8),
(9) and (10) after round 2, so those rulings and P12 to P14 have not been reviewed. Quinn signed
without a third round (CLAUDE.md allows none); the gift spec and the billing plan review those parts
when they are built. At signing (2026-11-11) Quinn also confirmed P3's and P5's yearly rules, P4's
interplay with P12, P12's and P13's terms, P14's trial reminder, and the quiet release's price (below).

**What it replaces.**
- D2's price and its 2026-10-16 marker; R2's trial length; R3 and its 2026-10-16 marker (the pause
  ends, and there is no academic-year price or term); §5.1's Billing line (the summer pause); and the
  old price, trial or pause where the body names them (§2, §4.2 step 2, §10's VISION diff, §13). Once
  this is signed, those markers are replaced, not appended to, by one pointing here.
- Amendment 2026-10-16: rulings (1)–(3), its sentence on the trial and the pause, its margin check
  (with the $0.80 revisit trigger, replaced by the check below) and its consequences paragraph. The
  6-month term was never built (the code is still at `academic_year` and $69.99), so nothing of it is
  removed. Rulings (4) and (5) stand: proof by the Pell award letter, checked once a year (made precise
  in P6), and no prices in grant applications.
- Amendment 2026-10-16b: its gate line "the terms (`site/terms.html`) carrying the Amendment 2026-10-16
  prices" now reads "the Amendment 2026-11-10 prices", and its open item's "the Pell price of Amendment
  2026-10-16" now means this amendment's Pell price. Its ruling (2), "a discounted price", is the first
  open item below.
- The waitlist design's Q4 ruling (the founding offer, and "Pell students pay the lower price, never
  both") is superseded by ruling (3).

> **The price (Quinn's rulings of 2026-11-10).**
> (1) **The short plan is $12.99, billed every 4 weeks** ("We should charge every 4 weeks rather than
> a month"), which is 13 charges a year. **There is no summer pause** ("no summer pause for monthly").
> Wherever its price appears, it says "every 4 weeks", never "a month".
> (2) **The yearly plan is $6.49 every 4 weeks, billed $84.37 once a year** ("$6.49/4 weeks for
> yearly"; 13 × $6.49), renewing yearly. Both plans are shown in the same unit ("Show both plans in the
> same unit"): the yearly plan, shown first, as "$6.49 every 4 weeks, billed $84.37 once a year. Renews
> yearly.", beside "$12.99 every 4 weeks". The page may call the year half price while $6.49 is no more
> than half of $12.99.
> (3) **There is no founding price** ("drop the founding price entirely"). The waitlist offers early
> access and invites, not a discount.
> (4) **Pell Grant recipients pay 50% less on either plan**, rounded down so the price is never more
> than half: **$6.49 every 4 weeks on the 4-week plan; on yearly, $3.24 every 4 weeks, billed $42.12 a
> year** (13 × $3.24). It is a price, not a free tier: D2's "no free tier" and "one edition" stand.
> (5) **The Pell price is claimed first and proved within 30 days** by uploading the award letter
> ("Claim now, upload within 30 days"). Reminders go out at the claim, on day 23 and on day 29, each
> naming the date and what happens next.
> (6) **Without an accepted letter by the deadline:** on the 4-week plan, every charge after the
> deadline is $12.99, and nothing already paid is charged again. On yearly, nothing more is charged:
> the $42.12 counts as half a year, so the plan ends 6 months after its first charge and renews at
> $84.37 unless the student cancels or moves to the 4-week plan. Knowlu never cuts off access inside a
> paid period over the letter, never charges the difference, and never sends anyone to collections.
> (7) **The free trial is 14 days**, card up front, cancel any time; R2 otherwise stands.
> (8) **The yearly plan carries a 30-day money-back guarantee** ("Give the 30-day money-back guarantee
> on the yearly plan"). Its terms are P12.
> (9) **A year can be given to a student** ("I like the gift to a student idea"): one payment at the
> regular yearly price, $84.37, that never renews. Its terms are P13, and it is designed in its own
> short spec.
> (10) **There is no referral program for now** ("No referrals for now").

**The rules that make (5)–(9) buildable.** The round-1 review found cases rulings (5)–(7) leave open.
These rules close them and are signed with this amendment.
- **P1. The claim's instant** is the subscription's creation (Checkout completed), not the moment the
  box is ticked. The deadline is that instant plus 30 × 24 hours, UTC. The reminders stop when a
  letter is accepted or the subscription ends. Turning off renewal does not stop them while (6) could
  still shorten a paid yearly plan: they then say the plan ends 6 months after its first charge unless
  a letter arrives, and name that date.
- **P2. A letter under check.** A letter uploaded before the deadline holds the deadline until it is
  decided. A rejection (not a Pell award, or not for the right award year, P6) gives 7 days from the
  rejection, or until the deadline if that is later, once; the rejection email names the new deadline.
- **P3. One trial per account, and one unproven claim per account.** After a claim lapses, the Pell
  price needs an accepted letter first. Without both, cancelling and subscribing again buys about 42
  days (a 14-day trial and one 4-week period) for $6.49, over and over. The yearly re-check of P6 is
  not an unproven claim: a student whose letter was accepted gets the 30 days at every re-check.
- **P4. A late letter.** On yearly, a letter accepted before the shortened plan ends restores the full
  year; one accepted after it ends (the $84.37 has renewed) brings the Pell price from the next
  renewal, with no refund of the difference (P12's money-back still applies to that renewal). On the
  4-week plan, it brings the Pell price from the next charge.
- **P5. Claims and switches after checkout.** A subscriber can claim the Pell price from Settings; it
  applies from the next charge, its 30 days run from the claim, and it counts as the one unproven
  claim. On yearly, a Settings claim with no accepted letter by its deadline lapses and the next
  renewal is at the regular price; the year already paid is not shortened. A plan
  switch inside the 30 days keeps the original claim instant; on a switch to yearly, (6)'s "first
  charge" is the switch's charge.
- **P6. The yearly re-check.** "Verified through" is the end of the award year on the accepted letter
  (30 June). The Pell price lasts to the first charge after that date, which is treated as a new claim
  with its own 30 days. The right award year is the one covering the claim instant, or the next one.
- **P7. Notice before a shortened year renews.** Before the shortened yearly renews at $84.37, a
  notice gives the amount, the date and how to cancel. The lawyer sets how far ahead.
- **P8. Refunds and disputes.** A refunded or disputed charge is not a paid period. The Pell spec
  covers both, and the webhook learns of both.
- **P9. Disclosure, before the card.** The app's subscribe step and Stripe Checkout state the
  every-4-weeks billing of (1), the billed amount of (2), on yearly the money-back terms of P12, and
  for a Pell claim (5) and (6) with both amounts ($12.99, $84.37) and the 6-month outcome, all before
  the card is entered. The consent record keeps the plan, the claim and the terms shown. Prices are
  shown "plus tax where it applies".
- **P10. Codes and old subscriptions.** Promotion codes stay for comp grants only, and no code applies
  to a Pell price. A subscription started before the switch keeps its price and its terms, the summer
  pause included, until cancelled, under its old plan name; the pause job stays for those
  subscriptions alone, and its resume path stays while any subscription is paused.
- **P11. Per-period figures.** Each yearly price is 13 times its shown per-period figure, so the
  display is exact: $6.49 × 13 = $84.37, and for Pell $3.24 × 13 = $42.12. A per-period figure that is
  not exact is rounded up to the cent, never down, and the billed amount is always beside it.
- **P12. The money-back guarantee** (8). On request within 30 days of a yearly charge, the first or
  any renewal, the whole charge is refunded; this covers a forgotten renewal. Access ends the day of
  the refund. After a money-back refund, the account gets no second one for 12 months. Pell yearly is
  included. The refunded charge is not a paid period (P8). The 4-week plan has no money-back.
- **P13. The gift year** (9). The giver pays $84.37 once, through a one-time checkout; it never renews,
  and there is no Pell price on a gift. The giver gets a code to hand over: Knowlu never asks the giver
  for the student's email or anything else about the student. The student redeems the code on their
  own account, and near the end of the year the student is asked whether to subscribe. A gift code is
  not a promotion code (P10). Codes never expire (the gift-card rules are on the lawyer's read), and an
  unredeemed code is refundable to the giver within 30 days of purchase. The gift spec settles whether
  the giver needs an account, what happens when a student who already pays redeems a code, whether a
  gift year counts as the account's trial (P3), and what the giver's purchase record holds.
- **P14. The trial reminder** (7). Three days before the first charge after the trial, an email gives
  the plan, the amount, the date and how to cancel (Quinn, 2026-11-11).

**Why these numbers.** The research put the most a student pays from their own money at about $10–12
a month. $12.99 every 4 weeks is above that on purpose: it is the price that makes the year the
obvious buy. Over a year it is 13 charges, $168.87. The year, $84.37, saves $84.50 of that (50%), and
$45.53 (35%) against a student who pays every 4 weeks only during the school year (about 10 charges,
$129.90). Yearly plans keep students far longer than monthly ones, and the year is taken in one
charge, $5.54 under what the old price earned in a year with the pause ($9.99 × 9 months = $89.91).
Both plans are shown per 4 weeks so the two figures compare directly. The yearly price is the risk: it
is about twice what the closest planners and the median education app charge for a year ($36–45). So
before Launch the quiet release's split between yearly and 4-week buyers is read, and the price comes
back to Quinn if the year sells poorly. For Pell, the major low-income consumer tiers (Amazon Prime
Access, Walmart+ Assist) sit at about half off. Nothing on record shows 75% drawing more students in
than 50%, while 75% needs at least twice the Pell buyers to earn the same (on what is kept, about 2.4
times on the 4-week plan and 2.6 times on yearly). How students prove eligibility matters more than
the depth: programs that check documents before granting the price reach 20–40% of those eligible,
and in Michigan's HAIL trial a free-tuition promise with no forms moved low-income students far more
than the same offer made conditional on proving need. Hence claim first, letter second. The trial:
across 17,000+ apps, trials of 10–16 days converted to paid at about the same rate as 5–9 days (46.6%
against 45.9%) but renewed the first time more often (72.0% against 62.8%); the data are
correlational.

**The margin check.** It assumes $0.60 per student per month to serve (about $0.55 per 4 weeks), with
Stripe at 2.9% + $0.30 and, because Managed Payments is already on (`HANDOFF.md`), also at 7.1% + $0.30:

| Plan | Price | Kept per charge, at 2.9% | Share at 2.9% | Share at 7.1% |
|---|---|---|---|---|
| 4-week | $12.99 | $11.76 | 91% | 86% |
| Yearly | $84.37 | $74.42 (a year served) | 88% | 84% |
| Pell 4-week | $6.49 | $5.45 | 84% | 80% |
| Pell yearly | $42.12 | $33.40 (a year served) | 79% | 75% |

Over a year the 4-week plan keeps about $152.87 of $168.87 at 2.9%. If serving costs double, the Pell
yearly keeps about 62% at 2.9% and 58% at 7.1%. A 14-day trial costs about $0.28 to serve, against $0.14
for 7 days. A money-back refund (P12) costs the Stripe fee, which Stripe keeps: about $2.75 on a $84.37
charge at 2.9%, and $6.29 at 7.1%.

**Decided at signing (Quinn, 2026-11-11):**
- **The quiet release's price** (Amendment 2026-10-16b, ruling 2, "a discounted price") is the regular
  prices with the Pell price and no other discount. This replaces 10-16b's "discounted"; VISION's pilot
  paragraph follows (Quinn's words, below).
- **P12's and P13's terms** as written above: the money-back on every yearly charge, renewals included;
  access ending the day of the refund; one money-back per account in 12 months; Pell yearly included;
  gift codes that never expire; an unredeemed gift refundable to the giver within 30 days.

**Open, decided before these prices ship (Quinn's call, or a spike):**
- **A 6-month plan.** Recommended: none at launch; revisit after the quiet release if the yearly's
  up-front price holds students back. If one is ever offered, the word "bi-annual" is never used,
  since many read it as every two years.
- **Managed Payments** is already on. Open: whether Stripe as merchant of record changes the seller the
  terms name, 10-16b's Kentucky registration item, and whether (6)'s conditional pricing can be
  expressed at all. The fee is read off the first non-zero live charge (the only live charge so far
  was at $0), and so is whether the fee is kept on a refund.
- **Shortening a paid year.** The repo never shortens a period today. Whatever mechanism is chosen must
  move the subscription item's period end, so that `entitlements.current_period_end` follows. A
  test-mode spike under Managed Payments is the Pell plan's first task: it proves a paid year can be
  shortened and restored again (P4), and Pell yearly is not offered until it passes.
- **The claim and the letter as data** (2026-10-16's open item, widened). The claim is itself a Pell
  status, recorded at day 0; Stripe sees it through the Pell price ids; someone or something reads the
  letter (recommended: a person, not a model, so there is no new transfer); and something is kept
  (recommended: only "verified through" and the award year, with the letter deleted once checked). All
  of it is on the privacy page before the claim ships, including that the consent log keeps the claim
  for its 3 years, and the Pell flag never enters telemetry or logs. The Pell lane and the waitlist lane each name which privacy bump carries their text, and in
  what order. The gift's purchase record (P13) is on the privacy page before gifts ship.
- **Cancelling a yearly plan.** Recommended: inside P12's 30 days, cancelling offers the money-back
  refund; after them, it stops the renewal, and the plan runs to the end of the year paid for, with no
  partial refund except where the law requires one.
- **The lawyer's read** (already 10-16b's gate) covers: the timing and placement of P9's disclosures;
  the conditional terms stated as amounts and dates; the notice windows (P7, and P14's 3 days before
  the first charge after the trial); the published terms' "the change will not apply to a period you have already paid
  for" and refund promise, against which (6) must be framed as a disclosed term; the every-4-weeks
  billing and how it is shown; the "half price" comparison with the 4-week plan, against the FTC's
  guides on price comparisons; P12's money-back terms; P13's gift codes against federal and state
  gift-card rules; yearly cancellation and state pro-rata refund rules; what the consent log holds;
  the annual reminder and the yearly renewal notice; Managed Payments as seller; and the award letter.

**Consequences (not done by this amendment).**
- **Quinn's words:** VISION's One edition line, its pilot paragraph's "discounted price" and Launch's
  "$9.99"; CLAUDE.md's Direction line.
- **Billing** (contract-level: money).
  - `billing-checkout`: four Stripe prices (4-week $12.99, `interval=week`, `interval_count=4`; yearly
    $84.37; Pell 4-week $6.49; Pell yearly $42.12; `academic_year` goes); the hard-coded cents map in
    `index.ts` that feeds the consent log; the trial (14 days, once per account); promotion codes
    (P10); the consent record (P9); the money-back refund path (P12); and a one-time gift checkout
    (P13, its own spec).
  - `stripe-webhook`: the plan and the Pell flag come from the price id, not the billing interval
    (today a 4-week subscription would get no plan, and `billing-jobs` would fail on it every day); it
    handles refunds, P12's included, and disputes (P8). The plan names for the four prices are chosen
    in the plan; the 4-week plan does not take the name `monthly`, which stays for subscriptions kept
    under P10, and existing `academic_year` rows map to the yearly plan.
  - `billing-jobs`: `priceOf` writes the amount and the interval actually billed ("every 4 weeks",
    never "per month" for the 4-week plan) into the reminder California requires; the pause job runs
    only for P10's kept subscriptions; the annual reminder stays, for every plan; and it sends P7's
    notice and P14's trial reminder.
  - The Stripe Customer Portal: Pell prices are never switchable there, and switches go through
    Knowlu's own endpoint (P5).
  - Test data that names `academic_year` (`cloud/supabase/migrations/testers_cases.ts`,
    `cloud/supabase/proofs/testers_staging.sql`).
- **The app:** the subscribe step's two price lines (`app/static/index.html`), the second subscribe
  button fixed to monthly (`console.js`, `#up-subscribe`), the other plan ids and the plan name shown
  in Settings (`console.js`), and `app/src/account.rs`'s `TOS_VERSION` and
  `checkout_url_at`, whose body a Pell claim changes. `account.rs` is on the contract list, so this goes
  to `contract-engineer` and `contract-reviewer`.
- **The site:** `site/index.html` (both plans per 4 weeks, the Pell line and the money-back line, and no
  free-months copy); `site/terms.html` (still at the older $69.99; its price-change promise,
  summer-pause section, annual reminder and refund lines, plus P12 and P13; a terms change);
  `site/subscribed.html` (the trial); `site/privacy.html` (the Pell data and the gift record, above).
- **Documents:** `docs/reference/app.md`'s price lines, `HANDOFF.md`'s Launch "$9.99" lines, and the
  onboarding redesign draft's payment line (`docs/specs/2026-10-23-onboarding-redesign-draft.md`).
- **The Pell claim** is new work, contract-level because it moves money: a spec for the claim (at
  checkout and from Settings), the upload, the check, the reminders, (6)'s outcomes and P1–P8, the
  yearly re-check, refunds and disputes, and the deletion of the letter.
- **The gift year** is new work, contract-level because it moves money: a short spec for P13 (the
  one-time checkout, the code, redemption, the end-of-year ask and the giver's refund).
- **The waitlist design** (`2026-11-09-waitlist-design.md`): its founding offer is decided as none and
  its Q4 is superseded. The waitlist plan leaves out everything the offer threads through:
  - the `founding`, `offer_version` and `offer_cutoff` columns (§3.1);
  - `waitlist_join`'s offer parameters and the `founding` that `waitlist_confirm` returns;
  - retention's founding facts, and the rejoin that keeps the flag;
  - the registry's offer row and the confirm page's offer display;
  - their tests, the title and §1's scope;
  - §9.1's privacy-page bullet about price offers.

  W7's test ("no 6.99, no founding under `site/`") stays as a standing guard, and the waitlist's prices
  row follows this amendment.

## Amendment 2026-11-17 — the price as ruled 2026-11-17: sold through Link, tax added at checkout, no Pell price for now, the refunds defined, the old plans retired, a price that can change (Quinn's rulings of 2026-11-17 and 2026-11-20) — **SIGNED by Quinn, 2026-11-20**

Authority: Quinn's rulings in the legal-pages session of 2026-11-17, recorded as R1–R12 and U1–U12 in §0
of the legal pages note (`docs/specs/2026-11-17-legal-pages-rewrite.md:96-180`, "the legal note"). This
amendment records only the price and billing ones: R2, R3, R4, U5, U6, U10, U11 and U12. Their words are
quoted as §0 gives them. §0 joins sub-points into one line each (`:98`), and where §0 paraphrases rather
than quotes, so does this text. The legal-only rulings (who "we" is and the courts, the contact
addresses, the authorization clause, accuracy, FERPA, liability, retention, the onboarding answers and
the model's view of titles) stay in the legal note.

(6) and (7) record Quinn's ruling of 2026-11-20, given in the session that drafted this amendment and
quoted above (6). (7) is Quinn's words alone; what follows it under *Reading (7)* is this amendment's
reading of them, not Quinn's. The ruling settles item 3 of §8 of the v0.4.1 pricing note
(`docs/specs/2026-11-19-v041-pricing-design.md`, "the pricing note"; it is in the v0.4.1 pricing lane's
worktree, not yet on `main`, and is cited here by section because it is being revised) *(marker 2026-11-30:
the note is on `main` now)*. (8) to (10)
answer the note's §8 items 5, 6 and 7 as the note recommended, and Quinn signed them with the rest. The
legal note's C26 (`:852`) and the pricing note's §8 item 1 ask for this amendment.

Reviewed twice (`docs/reports/2026-11-20-price-amendment-1117-review-r1.md`, `-r2.md`) and signed by
Quinn on 2026-11-20 ("sign"), taking every recommendation in O1–O5.

In this amendment a bare (n) is one of its own rulings. "11-10's (n)" and P1–P14 are Amendment
2026-11-10's; P15 is new here. A bare `:line` cite is to this spec, unless its sentence names another
document.

**What it replaces.**
- **Amendment 2026-11-10, by (5) (U6: the Pell price is dropped):**
  - 11-10's rulings (4), (5) and (6), whole (`:1033-1043`);
  - P1, P2, P4, P5, P6 and P7, whole (`:1054-1080`). Each exists only for the Pell price or for the
    year that 11-10's (6) shortens;
  - P3 after its first clause (`:1062-1065`). P3 now reads "One trial per account." Its unproven-claim
    rule, the $6.49 loop that rule guards against, and its sentence on P6's re-check go;
  - P8's "The Pell spec covers both" (`:1081-1082`). P8 now reads "A refunded or disputed charge is not a
    paid period, and the webhook learns of both.";
  - P9's "and for a Pell claim (5) and (6) with both amounts ($12.99, $84.37) and the 6-month outcome",
    and "the claim" in its consent-record sentence (`:1085-1086`);
  - P10's "and no code applies to a Pell price" (`:1088-1089`);
  - P11's "and for Pell $3.24 × 13 = $42.12" (`:1093`);
  - P12's "Pell yearly is included." (`:1097-1098`);
  - P13's "and there is no Pell price on a gift" (`:1100`).

  The legal note words U6 as superseding "the Pell parts of P1–P9 and P11" (`:160-163`). P10, P12 and
  P13 carry Pell clauses too. Quinn's words drop the deal as a whole, so those clauses go with it.
- **Amendment 2026-11-10, by (6) (the old plans are retired):**
  - P10's sentences on a subscription started before the switch, the pause job kept for it, and the
    pause's resume path (`:1089-1091`). They are moot: no paying subscription exists to keep. P10's
    first sentence (promotion codes for comp grants only) stands, and its title, "Codes and old
    subscriptions", becomes "Codes".
  - The consequences' "which stays for subscriptions kept under P10, and existing `academic_year` rows
    map to the yearly plan" (`:1195-1197`), and their "the pause job runs only for P10's kept
    subscriptions" (`:1199-1200`). Both are moot for the same reason.
- **The rest of Amendment 2026-11-10:**
  - *Decided at signing:* the quiet release's price is the regular prices, with no discount. It was "the
    regular prices with the Pell price and no other discount" (`:1146-1148`). The P12 line's "Pell
    yearly included" (`:1150`) goes.
  - *Open:* "Shortening a paid year" (`:1161-1164`) falls with the Pell price. So does "The claim and the
    letter as data" (`:1165-1171`), except two sentences that stand: the waitlist lane names which privacy
    bump carries its text, and the gift's purchase record is on the privacy page before gifts ship. In
    "Managed Payments" (`:1157-1160`), (1) settles the seller the terms name, and the question on 11-10's
    (6) is moot. The lawyer's read (`:1175-1182`) drops its Pell items: the conditional terms, the framing
    of 11-10's (6), P7's notice and the award letter.
  - *Consequences:* no Pell item is built. That is the two Pell Stripe prices (`:1188-1190`), the Pell
    flag (`:1193`), the Portal's Pell rule and P5's switching endpoint (`:1202-1203`), the change a Pell
    claim makes to `checkout_url_at` (`:1208-1209`), the site's Pell line (`:1211`), the privacy page's
    Pell data (`:1214`), *The Pell claim* (`:1217-1219`), and `billing-jobs`' "P7's notice"
    (`:1200-1201`). The rest of that block stands, the annual reminder for every plan included.
  - The Pell rows of the margin check (`:1137-1141`) and the Pell sentences of *Why these numbers*
    (`:1119-1125`) stay as the record of 11-10's reasoning. They no longer describe a price on offer.
- **Amendment 2026-10-16:** its ruling (4), proof by the Pell award letter, which 11-10 kept standing
  (`:1012-1014`), falls with (5). Its ruling (5), no prices in grant applications, stands.
- **Amendment 2026-10-16b:** its gate line, as 11-10 re-pointed it (`:1015-1016`), now reads "the
  Amendment 2026-11-10 prices, as Amendment 2026-11-17 amends them". Its open item on the Pell price
  (`:830-831`) is moot.

**What still stands** from Amendment 2026-11-10:
- 11-10's (1): $12.99 every 4 weeks, 13 charges a year, with no summer pause.
- 11-10's (2): the yearly plan, $6.49 every 4 weeks, billed $84.37 once a year, shown first as "$6.49
  every 4 weeks, billed $84.37 once a year. Renews yearly."
- 11-10's (3): no founding price.
- 11-10's (7) and P14: 14 days free, with the card taken first, and a reminder 3 days before the first
  charge.
- 11-10's (8) and P12: the 30-day money-back on each yearly charge.
- 11-10's (9) and P13: the gift year.
- 11-10's (10): no referral program.
- P3's one trial per account; P8, P9 and P11 without their Pell parts; P10's first sentence.
- 11-10's open items, less what this amendment settles: a 6-month plan (`:1154-1156`); in "Managed
  Payments", 10-16b's Kentucky registration item and the fee reading off the first non-zero live charge
  (`:1157-1160`); cancelling a yearly plan (`:1172-1174`); and the lawyer's read without its Pell items
  (`:1175-1182`).
- D2's "no free tier" and "one edition".

**The markers.** One marker that Amendment 2026-11-10 set carries price wording this amendment changes:
D2's, which names the Pell price. Applied at signing (2026-11-20): D2's marker is replaced, not
appended to (11-10's rule, `:1008-1009`), and now reads:

> *(amended 2026-11-10 and 2026-11-17: $12.99 every 4 weeks, or $6.49 every 4 weeks billed $84.37 once a
> year; sales tax is added at checkout where it applies; no Pell price for now; see Amendments 2026-11-10
> and 2026-11-17 at the end)*

§5.1's Billing marker (`:135`) carries no price wording, but (1) changes the seller its line names (O1).
Applied at signing (2026-11-20), it is replaced the same way and now reads:

> *(amended 2026-11-10 and 2026-11-17: no subscription has a summer pause; once Stripe Managed Payments
> is in effect for checkout, Knowlu is sold through Link; see Amendments 2026-11-10 and 2026-11-17 at the
> end)*

R2's marker (the 14-day trial, `:341`) and R3's (no academic-year price or term, and no summer pause for
new subscriptions, `:342`) carry no wording this amendment changes, and stay as they are. Under (6) every
subscription is a new one, so their words remain true.

> **The price and billing (Quinn's rulings of 2026-11-17, as the legal note's §0 records them).**
> (1) **Knowlu is sold through Link.** Under Stripe Managed Payments, Link is the seller of record (R2:
> "Seller of record: Stripe Managed Payments, so Link is the seller of record. Write the payment,
> receipt, cancellation, refund and dispute clauses around 'Sold through Link', and verify from Stripe's
> docs what Link does and what Knowlu does."; U5: "Keep Link as the seller of record in the draft."). U12
> confirms Managed Payments with Link as seller of record. **Prices are tax-exclusive:** "Sales tax is
> added at checkout where it applies." Every price sentence follows that (U12).
> (2) **The prices are Amendment 2026-11-10's, with no Pell price** (R3: "Prices: the signed amendment,
> with no Pell discount (Pell is dropped for now). $12.99 every 4 weeks, or the yearly plan at $84.37 once
> a year. 14 days free, with the card taken first and a reminder before the first charge. No summer pause.
> Keep the gift year if the amendment has it. Always write 'every 4 weeks', never 'a month'. Billing is
> moving to these prices in a later lane, so this terms text is published together with that lane.").
> (3) **Money back on the yearly plan, and a refund of a 4-week charge the student did not mean to make,
> defined tightly** (R4: "Refunds: a 30-day money-back guarantee on the yearly plan, plus a refund of a
> 4-week charge the student didn't mean to make (define this tightly). knowlu.com now says '30-day
> money-back guarantee on the yearly plan. Cancel anytime.' Follow 16 CFR 239.3: state every condition
> plainly."). The money-back is 11-10's (8) on P12's terms. The definition is approved (U11: the legal
> note's D7, cases (a)–(d)) and is P15 below.
> (4) **Today's `academic_year` plan counts as yearly for the money-back** (U10, given with the legal
> note's interim terms). It is moot under (6): no paying `academic_year` subscription exists, and none is
> sold again.
> (5) **There is no Pell price for now** (U6: "Get rid of the Pell Grant deal for now, we'll reapproach it
> later."). D2's "no free tier" and "one edition" stand.

> **The old plans, and prices that can change (Quinn's ruling of 2026-11-20).** "Again, we have zero
> customers right now. Just use the new prices. Make the changes that are necessary, and make sure that if
> we change prices in the future (lower or raise), we can make the proper adjustments"
> (6) **The old plans are retired.** Its premise is Quinn's statement that Knowlu has no paying
> customers ("we have zero customers right now"), so nothing is kept for an old subscription. The plan
> keys `monthly` and `academic_year`, and their prices ($9.99 and $69.99), are not sold again and are not
> carried forward. Every subscription is `four_weekly` ($12.99 every 4 weeks) or `yearly` ($84.37 once a
> year), the pricing note's keys (its D1); a comp grant is not a subscription. The pricing note's §8 item
> 3 recommendation (keep `academic_year` rows under their own name) is not taken: there are no rows to
> keep.
> (7) "make sure that if we change prices in the future (lower or raise), we can make the proper
> adjustments"

**Reading (6).**
- (6) takes effect when this amendment is signed. The code follows at the v0.4.1 switch; until then
  `billing-checkout` still sells the old plans (`cloud/supabase/functions/billing-checkout/index.ts:16-20`),
  and Amendment 2026-10-16b's gate keeps anyone outside the pilot from buying them.
- The premise is Quinn's statement, and the lane checks it before building on it. Its read-only look at
  production (the pricing note's §4, step 0) counts accounts, Quinn's and others, and entitlements by
  plan and status, and Quinn reads any old-price subscription in the live Dashboard. If it finds a paying
  subscription that is not on Quinn's own accounts, the lane stops and asks Quinn before the switch.
  An old-price subscription on Quinn's own accounts is not a customer's; it is ended before the switch,
  as the pricing note's §8 item 9 sets out.
- The interim terms Quinn approved under U10 (the legal note's §4, "Interim terms with bump A") do not
  publish. They describe the old plans (the summer pause on `monthly`, the money-back on `academic_year`),
  and the v0.4.1 terms take their place (the pricing note's D11), so bump A carries privacy only.

**Reading (7).** This amendment reads Quinn's words as:
- a price change follows one written procedure;
- each plan's amount lives in one place on the server, and every surface the code builds (checkout, the
  consent record, the billing emails, the app) reads it from there; the published terms state the price
  in their own version, under the runbook;
- whether a change also needs an app release or a terms release is the v0.4.1 pricing lane's design,
  written down in its runbook (`docs/reference/price-change.md`, not yet in the repository *(marker
  2026-11-30: it arrives with the lane's PR #91)*). This
  amendment does not decide it;
- each later price change is made by its own amendment, which says what happens to students already
  subscribed.

**The promises every later price change keeps.** Two promises are already made, and they bind every later
change:
- the live terms: "the change will not apply to a period you have already paid for", after notice by
  email "before it happens" (`site/terms.html:25`);
- the terms that publish with v0.4.1: notice "between 7 and 30 days ahead, with the new price, the date
  and how to cancel", and "A price change never applies to a period you have already paid for" (the legal
  note's §4, *The subscription*, `:625`; the window is `unverified (law)`).

The amendment that makes a change adds to these and never goes below them. What it decides is listed
under *Open for Quinn, at the time of a change*.

**P15. A 4-week charge the student did not mean to make** ((3); U11 approves the legal note's D7 and its
terms text, `:230-234`, `:648`). The 4-week plan has no money-back. A 4-week charge is refunded in full in
any of four cases:
- (a) it came after the student had cancelled or deleted the account;
- (b) the student was charged twice for the same period;
- (c) it was the first charge after the trial, and P14's reminder had not been sent;
- (d) the student forgot to cancel: they write within 7 days of the charge, cancel at the same time, and
  have had no refund under (d) in the last 12 months.

For (a) to (c) the student writes within 30 days of the charge. After a refund under (d), access ends the
day of the refund. A refunded charge is not a paid period (P8). Each case is checked from billing records
(Stripe's, and for (c) Knowlu's record of the reminder), never from how the student used Knowlu, so the
promise needs no telemetry (D7's reason).

**Refunds by hand until the webhook learns of them.** P12 and P15 publish with v0.4.1, but refunds and
disputes in the webhook (P8; the legal note's C12) do not (the pricing note's §7). Until they land, a
refund under P12 or P15 (d) is made by hand, and the subscription is cancelled in the same step, at once
rather than at period end, so that access ends the day of the refund and P8 holds. A refund under P15 (a)
also cancels the subscription at once if it is still running, because the student had already ended it.
A refund under (b) cancels nothing: it returns a second charge for a period that stays paid. (c) follows
O4.
Whether Knowlu or Link issues the refund under Managed Payments is `unverified (Stripe)`.

**Reading (1).** What Link does at checkout and for receipts, cancellation, refunds and disputes is
`unverified (Stripe)` here, as in the legal note (`:69-73`). The legal note's C5 and the pricing note's
T0r and S1 (its D7) record it before any page says it.

> **The pricing note's §8 items 5, 6 and 7, as the note recommends (signed 2026-11-20).**
>
> (8) **The app's subscribe step shows P9's price lines.** A2's wizard clause ("until then the wizard
> shows no price figure, trial length or plan price", `docs/specs/2026-11-17-v0.4.0-new-ui-design.md:26-27`)
> ends with the v0.4.1 lane, which moves billing to these prices. From then P9 governs the subscribe step.
> A2's homepage clause (knowlu.com shows pricing as "to be announced", with its money-back line) stands.
> *Why:* A2 kept prices out of the wizard only until billing moved, and P9 asks for the prices before the
> card is entered (the pricing note's D9).
>
> (9) **The upgrade sheet sells both plans, Yearly first, with the subscribe step's lines.** This replaces
> the ruling of 2026-09-14 that "the in-app overlay sells monthly only" (`HANDOFF.md:80`, under "Step 6
> decided 2026-09-14"). *Why:* the 4-week price "is the price that makes the year the obvious buy" (this
> spec, `:1111-1112`), so a sheet that sells only the 4-week plan sends a returning student to the plan
> the price steers away from (the pricing note's D9).
>
> (10) **The gift year stays signed (11-10's (9), P13), and the terms leave it out until the gift lane
> ships.** R3's "Keep the gift year if the amendment has it" keeps the ruling. The terms' *A year for
> someone else* paragraph publishes with the gift lane (the legal note's C24, `:849`). *Why:* the terms
> must not promise a checkout that does not exist (the pricing note's D11).

**Consequences (not done by this amendment).**
- **Where the work goes.** Quinn ruled on 2026-11-19 that pricing moves in v0.4.1, straight after the
  v0.4.0 tag (the pricing note's opening *Authority*). On timing that ruling is later than the v0.4.0
  note's and the legal note's v0.5.0, as the pricing note says. The v0.4.1 pricing lane (the pricing note
  and its plan, `docs/plans/2026-11-19-v041-pricing-plan.md`, neither yet on `main` *(marker 2026-11-30: both
  are now)*) builds the billing
  below, and the procedure and runbook of *Reading (7)*. It is Contract work: money, and `TOS_VERSION` on
  the contract list.
- **Billing.**
  - `billing-checkout` sells two plans, not 11-10's four: `four_weekly` and `yearly`, both tax-exclusive,
    with 14 days free once per account (P3). Today it sells `monthly` at 999 cents and `academic_year` at
    6999 (`cloud/supabase/functions/billing-checkout/index.ts:16-20`, `handler.ts:14-16`) with a 7-day
    trial (`handler.ts:59`). The cents map (`index.ts:20`) writes the amount a second time beside Stripe's
    price; *Reading (7)* asks for one place.
  - `stripe-webhook` takes the plan from the price id, with no Pell flag. Today it takes it from the
    interval (`stripe-webhook/handler.ts:66-67`). No new plan maps to the old price ids (6), once the
    production check of *Reading (6)* has found no paying subscription on them.
  - `billing-jobs`: `priceOf` writes each amount as text (`billing-jobs/handler.ts:71-73`), another place
    *Reading (7)* reaches. The summer pause runs only on `monthly` (`:130`); with no `monthly`
    subscription it has nothing to pause, and whether the job is removed is the lane's call.
  - P14's reminder, and Managed Payments in the checkout session ((1); the legal note's C5; the pricing
    note's D6 and D7).
  - Refunds and disputes in the webhook (P8, P12, P15; the legal note's C12) are not in v0.4.1 (the
    pricing note's §7). Until they land, refunds are made by hand, as above.
  - The pricing note's parts that keep the old plans for P10 follow (6): its D1's reading of the
    `academic_year` line, the old price ids its D2 keeps, its D10's old texts, its D11's old-subscriber
    paragraph and its §4 checklist's "Keep the old prices".
- **The app.** The subscribe step shows no price and sends `academic_year` or `monthly`
  (`app/static/js/wizard.js:33-34`, `:642`). The upgrade sheet's one Subscribe button sends `monthly`
  (`app/static/js/carried/account.js:83`, `:137`, `:214`). After v0.4.1 both send the new keys and
  show both plans with their price lines, Yearly first ((8), (9)). Settings' plan words (`app/static/js/pages/settings.js:32`)
  gain the 4-week plan, and the two old words have nothing left to label (6). `TOS_VERSION`
  (`app/src/account.rs:24`) moves with the new terms; it is on the contract list, so `contract-engineer`
  makes that commit and `contract-reviewer` reads it.
- **The pages.** `site/terms.html` still states $9.99 and $69.99, a seven-day trial, the summer pause and
  the old refund line (`site/terms.html:24`, `:28`, `:39`). Its new version, from the legal note's §4 as
  this amendment changes it, publishes with the billing move ((2); the pricing note's D11): P12 and P15,
  "Sold through Link" once Managed Payments is in effect for checkout, no Pell text (the legal note's
  D14), no old-subscriber paragraph (6) and no gift paragraph until the gift lane ships (10).
  `site/subscribed.html:13` still says seven days. The privacy page names Link once Managed Payments is
  in effect (the pricing note's D12). knowlu.com's pricing stays "to be announced" (`site/index.html:408`,
  `:430`). *(marker 2026-11-30: this bullet describes the pages on the day of signing. `site/terms.html` and
  `site/subscribed.html` now state the signed prices and the 14 days free.)*
- **Quinn's words.** VISION's One edition line (`VISION.md:153-154`, which still names $9.99, a 6-month
  term and a 75% Pell price), its pilot paragraph's "discounted" (`:234`) and Launch's "$9.99" (`:236`);
  CLAUDE.md's Direction line (`CLAUDE.md:199`). The pricing note's §8 item 13 asks for them before the
  tag. *(marker 2026-11-30: done 2026-11-27; both files state the signed prices.)*
- **Documents.** `HANDOFF.md` §1's billing lines, which still place billing in v0.5.0 (`:24-26`), and the
  runbook of *Reading (7)*, by `docs-keeper` with the lane.

**Not done by this amendment.** No code, page, VISION or CLAUDE.md line changes here; outside this
amendment, only the two markers *The markers* records change. The Pell price is not built. When Quinn reapproaches it, a new amendment states
it, and nothing superseded above comes back on its own. These stay unbuilt, or where 11-10 left them: the
gift lane; plan switching (P5 went with the Pell price and no rule replaces it; v0.4.1 turns switching off
in the Portal, the pricing note's D9); a 6-month plan; cancelling a yearly plan. Outside paid sign-ups
still wait on Amendment 2026-10-16b's gate.

**Confirmed at signing (2026-11-20).** These are labelled O1 to O5 so that "item N" in this amendment
means only the pricing note's §8 items.
- **O1. §5.1's Billing line** names "Stripe Checkout (hosted) for sign-up, … Stripe Tax for Kentucky and
  any other registrations" (`:135`). (1) changes who sells and who collects the tax. *Applied:* §5.1's
  marker is replaced with the conditional text recorded under *The markers*. The condition matches O2.
- **O2. (1) before Managed Payments is in effect for checkout.** The pricing note leaves open whether the
  account setting already makes every session Link's (its D7, readings (i) and (ii)), and it has a
  fallback that ships v0.4.1 naming Stripe (its D7, the fallback). (1) is read as the target: the pages
  say "Sold through Link" once it is true, and not before. *Confirmed:* the reading stands; the pricing
  note's §8 item 10 settles the release.
- **O3. U12's "every price sentence."** Read as the published pages, which carry "Sales tax is added at
  checkout where it applies."; the app and Stripe's page keep P9's shorter "plus tax where it applies".
  *Confirmed:* the reading stands.
- **O4. Access after a P15 (c) refund.** The approved terms say a refund "ends access the day it is
  made" (the legal note `:633`), and their refund cases name the end of access only for (d) (`:648`). P8
  says a refunded charge is not a paid period. Reading: a (c) refund with a cancel ends access that day
  (`:633`). A (c) refund without a cancel leaves the subscription running, and the refunded first period
  is the one exception to P8, which the refund webhook (the legal note's C12) must carry. *Confirmed:*
  the reading stands; the free first period is the cost of a reminder Knowlu failed to send.
- **O5. The grant application's Pell sentence.** Amendment 2026-10-16's ruling (5) put a Pell sentence,
  without numbers, in a seed-grant application (`:777-778`). (5) drops the Pell price for now. *Stays
  Quinn's to do:* check the submitted text. If it promised a Pell price, the next word to the grant says
  the price is being reapproached.

**Open for Quinn, at the time of a change.** The amendment that makes each change decides these, above
the promises every later price change keeps (above), never below them:
- **A raise:** how far ahead, within the published 7 to 30 days, students already subscribed are told,
  and when the new price reaches each plan. *Recommend:* at each student's next charge after
  the notice, so a yearly subscriber's raise waits for the renewal; never inside a paid period.
- **A cut:** whether students already subscribed move to the lower price, and from when. *Recommend:*
  everyone, at their first charge at least 7 days after the notice.
- **Either:** what the consent record keeps of the change, and the lawyer's read of the notice.

## Amendment 2026-11-21d — the new semester: suggest and confirm, one vault, `archived`, `term:` and `ends:` on class notes, the deadline (Quinn's rulings of 2026-11-21) — **SIGNED by Quinn, 2026-12-02**

Authority: Quinn's rulings 13, 17, 18 and 38 of 2026-11-21, recorded in the roadmap session's run ledger, a private
file, and quoted in draft D's §1 (`docs/specs/2026-12-01-amendment-draft-d-new-semester.md`); Quinn's ruling of
2026-10-02, kept. Reviewed twice (`docs/reports/2026-12-01-draft-d-review.md`,
`docs/reports/2026-12-01-draft-d-re-review.md`) and signed by Quinn on 2026-12-02 ("I sign Draft D as worded").

> **The new semester (Quinn's rulings of 2026-11-21, in the words Quinn signed on 2026-12-02).**
>
> (1) *D1, the status word.* **"A class that has ended keeps its note in `courses/`, with `status: archived`. That word is vault format from the day it is first written, and it is never renamed."**
>
> (2) *D2, the term field, and a class's end date.* **"Every class note Knowlu makes from v0.4.6 on carries a `term:` field, set when the note is created; a note without one stays valid. A class code taken again in a later term gets a term suffix on its slug only when its slug is taken; the earlier note keeps its slug. A class note made from the school's list may also carry `ends:`, the school system's own end date for that class, as a date: the class's own date, never a school's calendar in code."**
>
> (3) *D3, suggest and confirm, and the leftovers.* **"Knowlu proposes ending a class once it has passed its own end date and nothing of the student's in it is still due, and marks no class ended until the student confirms. From v0.4.6 on, an ended class's leftover tasks are offered on a review card, however the class was ended; their grade notes stay as they are and read as final."**
>
> (4) *D4, one vault, onboarding's steps again.* **"A new term never makes a new vault. Its classes are added by running onboarding's source steps again, inside the app."**
>
> (5) *D5, the deadline.* **"The new-semester core (v0.4.6) is released as soon as it can be, and by 2027-01-11."**
>
> (6) *S1, decision 11 of the syllabus spec (`docs/specs/2026-10-05-syllabus-class-times-design.md`).* Decision 11 now reads "**LMS session:** step 1 runs only inside the wizard's sign-in, or the same sign-in when the app adds a term's classes, right after `capture_courses`; no use of the kept grades profile." It was signed as "**LMS session:** step 1 runs only inside the wizard's sign-in, right after `capture_courses`; no LMS command in the console and no use of the kept grades profile." Decision 11 carries the new sentence in a dated marker, and the three passages that say the same, `:222`, `:263-271` and `:1156` of that spec, carry a marker with no new words.
