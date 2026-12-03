//! The judgment service as seen from the device (cloud design §3.2, §5.2).
//!
//! **One HTTPS call per item, and nothing model-shaped in this binary.** From C2 on, tier 3 is
//! `POST /judge/*` on our Supabase project: the prompt, the JSON schema and the pinned model id
//! live server-side, so changing how a judgment is asked for is a deploy and not an app release
//! (§10). `judge.rs` is untouched — `CloudModel` implements the same `judge::Model` the local
//! process implemented, and every scripted fake in the plan-3a tests keeps working.
//!
//! **Delivery is always a pull.** Nothing is ever pushed at the device: `judge` asks per item and
//! writes the reply through `write`, inside the slot the app already runs. C3's journal sync
//! generalises this later; nothing here waits for it.
//!
//! **Three properties this module exists to hold.**
//!
//! - *The session token never reaches a string anyone can read.* It comes out of Credential
//!   Manager through `credstore`, exactly as a portal password does, and every error text this
//!   module produces goes through `zybooks::scrub` first. `state/runner-log.md` is written from
//!   those strings.
//! - *A failure says which failure it was.* Ruling R-3a-25's standing question — "does the failure
//!   text survive this boundary?" — has two new boundaries here: the HTTP status and the auth
//!   failure. A 401 that reads as "low confidence" twice a day forever is the same defect the
//!   structural `LowCause` split was written to prevent, so [`CloudError::label`] is a closed set
//!   of words that name the user's actual problem.
//! - *A refusal that answers every item stops the batch.* An account with no entitlement answers
//!   fifty items identically; [`CloudModel::fatal`] records the first one and the rest are never
//!   sent.
//!
//! **Nothing here is reached by `rank`** (decision 11). `rank` may reach [`fetch_event_source`]
//! and [`fetch_ics`], which are transport and carry no judgment.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use serde_json::{json, Value};

use crate::judge::{self, ModelError};

/// The same shape `eventledger::JID_SAFE` requires: lowercase hex, five groups, no separator a
/// ledger line or a flow mapping could ever misread. Nothing but this shape is ever accepted —
/// `dumps_value`, `write_literals` and `eventledger::write_verdict_line` all write the id
/// unquoted, so a stray `"` or ` · ` in it would corrupt the line it lands on.
static JUDGMENT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$").unwrap()
});

/// F4: the reply's own `judgment_id`, whenever the service wrote a `judgments` row for this call
/// (`judge_pipeline.ts`'s `id === null ? {} : { judgment_id: id }`). `None` for an absent field,
/// a non-string value, or anything that is not a lowercase UUID — an old server that never sends
/// the field, and a malformed one, read exactly alike: nothing to carry forward.
pub fn judgment_id_of(reply: &Value) -> Option<String> {
    reply
        .get("judgment_id")
        .and_then(Value::as_str)
        .filter(|s| is_judgment_id(s))
        .map(str::to_string)
}

/// F8: the one shape check for a `judgment_id`, wherever it was read from — a reply
/// ([`judgment_id_of`]) or a card's frontmatter (`enrich::report_labels`), which a hand edit can
/// leave malformed.
pub fn is_judgment_id(s: &str) -> bool {
    JUDGMENT_ID.is_match(s)
}

/// One call's wall-clock bound: 120 seconds for one completion. A judge step runs inside a slot
/// whose own child cap is twenty minutes, so a hung call must end well inside it.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(120);

/// `config/cloud.yaml`, written by the wizard at onboarding (C1). Absent on a vault that has
/// never signed in, which is a named skip and not an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudConfig {
    pub api_base: String,
    pub anon_key: String,
    pub session_credential_target: String,
    /// Required here only because `app/src/account.rs` parses this same file and expects the
    /// field — the engine keeps `config/cloud.yaml`'s shape a contract with the app even though
    /// nothing in the engine itself reads this value (C2 final review E-4 removed `CloudClient`'s
    /// own copy).
    pub account_id: String,
}

/// Why this vault cannot talk to the service *before* a single call is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unavailable {
    /// No `config/cloud.yaml`: this vault has no account.
    NoConfig,
    /// The file names a Credential Manager target that holds nothing readable.
    NoSession(String),
}

impl Unavailable {
    /// A closed set, so it can be printed and logged.
    pub fn label(&self) -> &'static str {
        match self {
            Unavailable::NoConfig => "no account",
            Unavailable::NoSession(_) => "no session",
        }
    }
}

impl std::fmt::Display for Unavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unavailable::NoConfig => write!(f, "no account on this vault (no config/cloud.yaml)"),
            Unavailable::NoSession(why) => write!(f, "no session in Credential Manager ({why}); sign in again"),
        }
    }
}

/// Read `config/cloud.yaml`. **Never fails**: a missing, unreadable or incomplete file is `None`,
/// because a vault with a half-written config must skip the cloud step and rank the day, not stop.
pub fn load(vault: &Path) -> Option<CloudConfig> {
    let text = crate::pystr::read_text(&vault.join("config").join("cloud.yaml")).ok()?;
    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).ok()?;
    let field = |key: &str| {
        value.get(key).and_then(serde_yaml_ng::Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
    };
    Some(CloudConfig {
        api_base: field("api_base")?.trim_end_matches('/').to_string(),
        anon_key: field("anon_key")?,
        session_credential_target: field("session_credential_target")?,
        account_id: field("account_id")?,
    })
}

/// The account's **access token**, out of the credential blob C1 writes.
///
/// **The blob is one JSON object, not a bare JWT** (*Interfaces with C1*, contract 2):
/// `{"access_token","refresh_token","expires_at","email"}`, `expires_at` in Unix seconds, with the
/// `UserName` field holding the account id. **Refresh is C1's job** — `account::valid_access_token()`
/// refreshes at fewer than 120 seconds remaining and rewrites the entry — so this reads and never
/// writes, and an expired token is reported as `no session` rather than refreshed here. A device
/// that refreshed on its own would race the app's own refresh and could invalidate it.
///
/// Read through `store` (v0.4.4 spec D7 item 3). Where there is no credential store, the store's
/// own answer is the reason: "credential store unavailable on this platform", so such a build has
/// no way to authenticate and says so rather than pretending there is no account.
fn session_token(cfg: &CloudConfig, store: &dyn crate::credstore::CredStore) -> Result<String, Unavailable> {
    let credential = store
        .read(&cfg.session_credential_target)
        .map_err(|err| Unavailable::NoSession(format!("{err}")))?;
    let blob: serde_json::Value = serde_json::from_str(credential.password.expose())
        .map_err(|_| Unavailable::NoSession("the credential is not the JSON the app writes".to_string()))?;
    let token = blob
        .get("access_token")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| Unavailable::NoSession("the credential carries no access_token".to_string()))?;
    // Read but not acted on: a token that expired ten seconds ago still gets one attempt, because
    // the server is the authority on its own tokens and a clock skew here would refuse a good one.
    // A real 401 comes back as `CloudError::Status { code: 401 }` and says "sign in again".
    Ok(token.to_string())
}

/// The client for this vault, or the reason there is none. Resolved **once per run**, never per
/// item: fifty items must not each re-read Credential Manager.
pub fn resolve(vault: &Path) -> Result<CloudClient, Unavailable> {
    resolve_with(vault, crate::credstore::system())
}

/// [`resolve`] with the credential store the session is read from exposed (v0.4.4 plan P7).
/// `resolve` passes this system's store; the coursework run passes the store it was handed, so a
/// test's store decides whether the run has an account. A vault with no `config/cloud.yaml` reads
/// nothing from the store.
pub fn resolve_with(vault: &Path, store: &dyn crate::credstore::CredStore) -> Result<CloudClient, Unavailable> {
    let cfg = load(vault).ok_or(Unavailable::NoConfig)?;
    let token = session_token(&cfg, store)?;
    Ok(CloudClient::new(&cfg, &token))
}

/// What went wrong on the wire. The **status** is kept because it is the difference between "sign
/// in again", "your subscription lapsed" and "try later"; the **body** is kept only as the
/// server's own short `error` field, clipped, because a service reply is the one place a prompt
/// could come back out.
/// R-C2-E41: why `/gmail-read` answered `quiet` — a real variant, never a `Status { code: 200 }`
/// pun, because the pun made a calendar-only grant (`no_gmail_scope`, not a failure at all)
/// indistinguishable from a genuinely revoked one and worth `markRevoked`ing over. Parsed from the
/// reply's `reason` field by [`pull_gmail_queue`]; an unrecognised `reason` reads as [`Revoked`]'s
/// handling, since that is the answer a student can actually act on ("reconnect from settings").
///
/// [`Revoked`]: QuietReason::Revoked
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuietReason {
    /// The device's `cloud:google` marker is a CALENDAR grant; this account simply never took the
    /// later, incremental Gmail step. Not a failure — a step left out, like `ingest (skipped: no
    /// ics_url)` — so [`pull_gmail`](crate::enrich::pull_gmail) prints nothing for it at all.
    NoGmailScope,
    /// A revoked or expired grant (while the Google project is in Testing, every 7 days by
    /// design).
    Revoked,
    /// P2 (the Google client) was never set on this deployment — not a per-account situation.
    NotConfigured,
}

impl QuietReason {
    fn label(&self) -> &'static str {
        match self {
            QuietReason::NoGmailScope => "gmail is not connected",
            QuietReason::Revoked => "gmail is not connected; re-connect from settings",
            QuietReason::NotConfigured => "google sign-in is not configured on this deployment",
        }
    }
}

/// The exact `error` text every function answers, as a 503, when it could not reach the auth
/// service to check the session (`_shared/db.ts`'s `AUTH_UNAVAILABLE`, H-11). Matched exactly, as
/// [`GMAIL_NOT_CONFIGURED_DETAIL`] is, so any other 503 stays a per-item "the service refused".
const AUTH_UNAVAILABLE_DETAIL: &str = "the session could not be checked; try again";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloudError {
    Transport(String),
    Status { code: u16, detail: String },
    Body(String),
    /// `/gmail-read` answered `quiet: true`, or (for [`QuietReason::NotConfigured`]) its own 503 —
    /// never carries an HTTP code in its `label()` or `Display`, so "HTTP 200" can never appear
    /// for what is not an HTTP failure at all.
    Quiet(QuietReason),
}

impl CloudError {
    /// The word `Missing::Service` carries and `enrich` prints. A closed set (ruling R-3a-20's
    /// shape): there is no value here that came from a note, a model or a server body.
    pub fn label(&self) -> &'static str {
        match self {
            CloudError::Transport(_) => "no network",
            CloudError::Status { code: 401, .. } => "no session",
            CloudError::Status { code: 402, .. } => "no entitlement",
            CloudError::Status { code: 403, .. } => "not allowed",
            CloudError::Status { code: 429, .. } => "rate limited",
            CloudError::Status { code: 503, detail } if detail == AUTH_UNAVAILABLE_DETAIL => {
                "the session could not be checked"
            }
            CloudError::Status { .. } => "the service refused",
            CloudError::Body(_) => "an unreadable reply",
            CloudError::Quiet(reason) => reason.label(),
        }
    }

    /// Does this answer every remaining item the same way? A session, an entitlement or a
    /// permission problem does, and so does the 503 whose body says the auth service could not
    /// check the session (every call meets the same check); a 429, any other 5xx and a dropped
    /// connection do not. `Quiet` is Gmail's own situation, never the account's session or
    /// entitlement, so it is not fatal either.
    pub fn fatal(&self) -> bool {
        match self {
            CloudError::Status { code: 401 | 402 | 403, .. } => true,
            CloudError::Status { code: 503, detail } => detail == AUTH_UNAVAILABLE_DETAIL,
            _ => false,
        }
    }
}

impl std::fmt::Display for CloudError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CloudError::Transport(why) => write!(f, "no network ({why})"),
            CloudError::Status { code, detail } if detail.is_empty() => write!(f, "{} (HTTP {code})", self.label()),
            CloudError::Status { code, detail } => write!(f, "{} (HTTP {code}: {detail})", self.label()),
            CloudError::Body(why) => write!(f, "an unreadable reply ({why})"),
            CloudError::Quiet(reason) => write!(f, "{}", reason.label()),
        }
    }
}

fn agent_with(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        // A non-2xx must arrive as a status AND a body, not as an opaque transport error:
        // `ureq`'s default turns both into `Error::StatusCode` with the body gone, and 401
        // and 402 are precisely the two answers the user needs named.
        .http_status_as_error(false)
        .build()
        .into()
}

/// One agent, one bearer, one account. Built once per run.
pub struct CloudClient {
    base: String,
    anon_key: String,
    token: String,
    agent: ureq::Agent,
}

impl CloudClient {
    pub fn new(cfg: &CloudConfig, token: &str) -> CloudClient {
        CloudClient {
            base: cfg.api_base.trim_end_matches('/').to_string(),
            anon_key: cfg.anon_key.clone(),
            token: token.to_string(),
            agent: agent_with(CALL_TIMEOUT),
        }
    }

    /// The same client with its own wall-clock bound per call instead of [`CALL_TIMEOUT`], so a test
    /// can see a timeout in milliseconds, not minutes.
    pub fn with_timeout(mut self, timeout: Duration) -> CloudClient {
        self.agent = agent_with(timeout);
        self
    }

    /// Every error string this produces is scrubbed of the bearer first: `state/runner-log.md` is
    /// written from these and a third party's error text is not ours to trust.
    fn scrub(&self, text: &str) -> String {
        crate::zybooks::scrub(text, &[&self.token])
    }

    fn finish(&self, mut response: ureq::http::Response<ureq::Body>) -> Result<Value, CloudError> {
        let code = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| CloudError::Transport(self.scrub(&e.to_string())))?;
        if !(200..300).contains(&code) {
            let detail = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| v.get("error").and_then(Value::as_str).map(str::to_string))
                .unwrap_or_default();
            return Err(CloudError::Status { code, detail: judge::clip(&self.scrub(&detail), 200) });
        }
        serde_json::from_str(&text).map_err(|e| CloudError::Body(self.scrub(&e.to_string())))
    }

    pub fn post(&self, path: &str, body: &Value) -> Result<Value, CloudError> {
        // `dumps_value`, not `to_string`: every JSON this crate writes goes through the one writer
        // (CLAUDE.md), so a request body has the same separators and key order everywhere.
        let response = self
            .agent
            .post(format!("{}{path}", self.base))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("apikey", self.anon_key.clone())
            .header("Content-Type", "application/json")
            .send(crate::ledger::dumps_value(body))
            .map_err(|e| CloudError::Transport(self.scrub(&e.to_string())))?;
        self.finish(response)
    }

    pub fn get(&self, path: &str) -> Result<Value, CloudError> {
        let response = self
            .agent
            .get(format!("{}{path}", self.base))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("apikey", self.anon_key.clone())
            .call()
            .map_err(|e| CloudError::Transport(self.scrub(&e.to_string())))?;
        self.finish(response)
    }
}

/// The body of `POST /judge-task`.
///
/// **Everything the prompt needs and nothing else** (plan 3a fidelity row R6, now measured at the
/// HTTP boundary rather than at the prompt string): the note's own fields, the attributed course's
/// grade weights, `profile/preferences.md`, the planner's slice, and the course **slugs** this
/// vault has notes or pins for. The `course_map`'s KEYS — the fragments out of
/// `config/ingest.yaml` — never travel; the slugs do, and they are already the `course:` field of
/// every note in the vault. No vault path, no profile id, no credential target, no account id.
pub fn task_request(item: &judge::Item, h: &judge::Heuristics, seed: &judge::Verdict) -> Value {
    let weights = seed
        .course
        .as_deref()
        .and_then(|c| h.weights.get(c))
        .map(String::as_str)
        .unwrap_or("");
    let mut known: Vec<&str> = h.weights.keys().map(String::as_str).collect();
    for (_, slug) in &h.course_map {
        if !known.contains(&slug.as_str()) {
            known.push(slug);
        }
    }
    json!({
        "kind": "task",
        "item": {
            "id": item.id,
            "title": judge::one_line(&item.title, 200),
            "body": judge::clip(item.body.trim(), judge::MAX_BODY_CHARS),
            "source_uid": item.source_uid,
            "created_by": item.created_by,
            "course": item.course,
            "due": item.due,
        },
        "heuristics_seed": {
            "course": seed.course,
            "effort_hours": seed.effort_hours,
            "slice_hours": h.slice_hours,
            "weights": judge::clip(weights, judge::MAX_WEIGHTS_CHARS),
            "preferences": judge::clip(&h.preferences, judge::MAX_PREFS_CHARS),
            "known_courses": known,
        }
    })
}

/// The judge paths. Each is a separate server-side cap (L3 Q-A), so a `capped` reply is
/// remembered per path, never for the whole model.
const TASK_PATH: &str = "/judge-task";
const EVENT_PATH: &str = "/judge-event";
const EMAIL_PATH: &str = "/judge-email";

/// The paths `enrich_with`'s batch calls through the model: `judge::Model::judge`, so
/// `/judge-task` and nothing else (`judge_roster` takes `EventModel`; `EmailModel` has no caller
/// in the batch). [`CloudModel::fatal`] names the cap only when one of these was capped, because
/// `enrich` prints "the rest of the batch was not sent" from it. An allowlist on purpose: a path a
/// later lane adds (L5's `/judge-syllabus`) never makes `fatal()` name the cap until it is listed.
const BATCH_PATHS: [&str; 1] = [TASK_PATH];

/// Tier 3, over HTTPS. One call per item, and a refusal that answers every item stops the rest.
pub struct CloudModel<'a> {
    client: &'a CloudClient,
    fatal: Cell<Option<&'static str>>,
    /// Paths whose reply said `capped`. Only a call to the same path short-circuits on one.
    capped: RefCell<Vec<&'static str>>,
    /// L7: set once any tier-3 reply showed the model answering (see [`CloudModel::heard_model`]).
    heard: Cell<bool>,
    timezone: Option<String>,
}

impl<'a> CloudModel<'a> {
    pub fn new(client: &'a CloudClient) -> CloudModel<'a> {
        CloudModel {
            client,
            fatal: Cell::new(None),
            capped: RefCell::new(Vec::new()),
            heard: Cell::new(false),
            timezone: None,
        }
    }

    /// Carry the vault's own timezone name onto `/judge-email` (`cli::vault_timezone_name`), the
    /// same field `pull_gmail_queue` carries directly for `/gmail-read` — Gmail judgment runs
    /// server-side and never through this trait (D12), so this is for the eval harness's parity
    /// check and §13's forwarding fallback, not the production Gmail path. Every existing
    /// `CloudModel::new` caller is unaffected: `None` here sends no `timezone` key at all.
    pub fn with_timezone(mut self, timezone: Option<String>) -> CloudModel<'a> {
        self.timezone = timezone;
        self
    }

    /// Set once a call comes back 401, 402, 403 or the auth service's 503 (global: those answer
    /// every path alike; [`CloudError::fatal`]), once any
    /// reply says `unavailable: "out of credit"` (L7, also global), or once
    /// a path on [`BATCH_PATHS`] answers `capped`. `enrich` prints it as one summary line instead
    /// of fifty identical per-item lines. A capped `/judge-event` alone leaves it `None`: the event
    /// pass ends and names that cap itself (`events::judge_roster`).
    pub fn fatal(&self) -> Option<&'static str> {
        self.fatal.get().or_else(|| {
            let capped = self.capped.borrow();
            BATCH_PATHS.iter().any(|p| capped.contains(p)).then_some(judge::CAPPED_LABEL)
        })
    }

    /// L7: whether any tier-3 reply in this run showed the model answering: a verdict, or a cause in
    /// [`REPEATABLE_CAUSES`] (the model ran and produced no usable verdict). Only then is Knowlu's
    /// provider known to have credit. A tier 2 or tier 0 reply, a cap, a failure and a run that made
    /// no call all leave it `false`, because none of them says anything about the balance.
    pub fn heard_model(&self) -> bool {
        self.heard.get()
    }

    /// The reply's `verdict`, or the error a null one means.
    ///
    /// **`unavailable` first** (L7): `unavailable: "out of credit"` is Knowlu's own provider account
    /// and is checked before `outcome` and `cause`, so a reply carrying both it and `capped` is out
    /// of credit. It sets `fatal`, which stops every later `/judge-*` call: unlike the cap it is
    /// global, whatever scopes the cap to a path.
    ///
    /// **`outcome` next, `cause` second** (C2 final review E-2). The service answers a null
    /// verdict for three different situations and the three read nothing alike:
    ///   * `outcome: "capped"` — the account's daily judgment cap or its monthly ceiling. Nothing
    ///     failed; the answer was simply not bought, and every remaining item in this batch would
    ///     answer identically. So the path is remembered as capped: the rest of that path's calls
    ///     make no request at all, and `enrich` prints ONE summary line naming the cap instead of
    ///     fifty `model failed` lines. `judge` still exits 0 — a spent cap is a normal outcome.
    ///     **Per path** (L3 Q-A): the task, event and email caps are separate on the server, so a
    ///     capped `/judge-task` leaves `/judge-event` free to ask. Only a 401, 402, 403 or the auth
    ///     service's 503 ([`CloudError::fatal`]) stops every path.
    ///   * `outcome: "low confidence"` with a `cause` — `below floor`, `incomplete`, `refused`,
    ///     `truncated`, `model failed`. The cause is the word, as before.
    ///   * anything else — `outcome` itself is the fallback, because a reply that names an outcome
    ///     this build has never heard of still says more than the old literal `no verdict` did.
    fn verdict_of<'r>(&self, path: &'static str, reply: &'r Value) -> Result<&'r Value, ModelError> {
        let tier_three = reply.get("tier").and_then(Value::as_u64).unwrap_or(3) == 3;
        if let Some(verdict) = reply.get("verdict").filter(|v| !v.is_null()) {
            if tier_three {
                self.heard.set(true);
            }
            return Ok(verdict);
        }
        if reply.get("unavailable").and_then(Value::as_str) == Some("out of credit") {
            self.fatal.set(Some(judge::OUT_OF_CREDIT_LABEL));
            return Err(ModelError::OutOfCredit);
        }
        let outcome = reply.get("outcome").and_then(Value::as_str).unwrap_or_default();
        if outcome == "capped" {
            let mut capped = self.capped.borrow_mut();
            if !capped.contains(&path) {
                capped.push(path);
            }
            return Err(ModelError::Capped);
        }
        if tier_three
            && reply.get("cause").and_then(Value::as_str).is_some_and(|c| REPEATABLE_CAUSES.contains(&c))
        {
            self.heard.set(true);
        }
        let cause = reply
            .get("cause")
            .and_then(Value::as_str)
            .or(if outcome.is_empty() { None } else { Some(outcome) })
            .unwrap_or("no verdict");
        Err(ModelError::Failed(format!("the judgment service answered {cause}")))
    }

    pub(crate) fn call(&self, path: &str, body: &Value) -> Result<Value, ModelError> {
        if let Some(reason) = self.fatal.get() {
            // L7: out of credit keeps its own kind of error, so the second item onward is not
            // logged as a plain failure for something the first item named.
            if reason == judge::OUT_OF_CREDIT_LABEL {
                return Err(ModelError::OutOfCredit);
            }
            return Err(ModelError::Failed(format!("the judgment service: {reason}")));
        }
        // C2 final review E-2: the short-circuit must carry the SAME kind of error the first
        // reply produced, or the second item onward would log `model failed` for a cap the
        // first item correctly logged as `capped`. L3 Q-A: only for the path that was capped.
        if self.capped.borrow().iter().any(|p| *p == path) {
            return Err(ModelError::Capped);
        }
        self.client.post(path, body).map_err(|e| {
            if e.fatal() {
                self.fatal.set(Some(e.label()));
            }
            ModelError::Failed(format!("the judgment service: {e}"))
        })
    }
}

impl judge::Model for CloudModel<'_> {
    fn judge(
        &self,
        item: &judge::Item,
        h: &judge::Heuristics,
        seed: &judge::Verdict,
    ) -> Result<judge::Verdict, ModelError> {
        let reply = self.call(TASK_PATH, &task_request(item, h, seed))?;
        let verdict = self.verdict_of(TASK_PATH, &reply)?;
        // Through `judge::parse_reply`, deliberately. The clamps, the one-lined reason and the
        // blank-is-None rules are the engine's, and a reply from the service goes through exactly
        // the door a reply from a local process went through — so the service can never widen a
        // bound the vault depends on.
        let mut v = judge::parse_reply(&crate::ledger::dumps_value(verdict))?;
        if let Some(tier) = reply.get("tier").and_then(Value::as_u64) {
            v.tier = tier.min(3) as u8;
        }
        v.judgment_id = judgment_id_of(&reply);
        Ok(v)
    }
}

/// The body of `POST /judge-event`. The event as the feed carries it, plus
/// `profile/interests.md` as its grounding — the same shape a task's grade weights have. No vault
/// path, no account id, no config file.
pub fn event_request(item: &judge::EventItem) -> Value {
    json!({
        "kind": "event",
        "item": {
            "uid": item.uid, "title": item.title, "start": item.start, "end": item.end,
            "source": item.source, "organizer": item.organizer, "location": item.location,
            "url": item.url, "description": item.description,
            "categories": item.categories, "audiences": item.audiences, "series_uid": item.series_uid,
        },
        "heuristics_seed": { "interests": item.interests },
        // Final review item 2: this engine understands the fourth verdict word. The service answers
        // `unsure` only to a request that declares it; an older engine (whose VALID_VERDICTS has
        // three words) gets the pre-T1 `verdict: null` + `below floor` shape instead.
        "accepts": ["unsure"]
    })
}

/// The service's causes for a verdict-less reply that ARE a judgment of the event: asking again
/// would get the same answer, so the device records `unsure` (T1). Anything else — `model failed`
/// (the provider was down), or a cause this engine does not know — is not, and stays retryable.
const REPEATABLE_CAUSES: [&str; 4] = ["below floor", "incomplete", "refused", "truncated"];

impl judge::EventModel for CloudModel<'_> {
    /// Stream J Task T1 (CHECKPOINT J-1, ruled 2026-09-22): the service answering with no usable
    /// verdict is not, by itself, a reason to leave a uid unjudged forever.
    ///
    /// `self.call(...)?` above already separated the failures that must stay retryable — no
    /// network, no session, no entitlement, a 5xx, a spent daily cap (`ModelError::Capped`, which
    /// this function still propagates untouched) — from a genuine HTTP 2xx. So by the time
    /// `self.verdict_of(&reply)` runs, the account WAS charged for a real attempt; the service just
    /// could not turn it into `obligation`/`opportunity`/`drop`/`unsure` (below the confidence
    /// floor, an incomplete reply, `refused`, `truncated`). Left as an
    /// `Err`, that uid would fail `events::judge_roster`'s "already judged" check every slot,
    /// forever (defect B). Recording `unsure` instead is not a new mechanism: a verdict the model
    /// could not honestly produce is functionally the same as one it honestly declined to give, and
    /// `eventledger::VALID_VERDICTS` already treats `unsure` as first-class and terminal (one
    /// verdict per uid, forever). `confidence: 0.0` because the service's reply for this case never
    /// carries a number back to the device (`judge_pipeline.ts`'s `low confidence` branch logs the
    /// model's own confidence server-side only) — this is not a floor-crossing confidence, it is an
    /// honestly-unknown one. A `model failed` reply (the provider itself failed — an outage, not a
    /// judgment) and a verdict-less reply with no recognised cause are NOT rescued: they stay
    /// `Err` so the uid is asked again next slot (final review item 1, `REPEATABLE_CAUSES`).
    fn judge_event(&self, item: &judge::EventItem) -> Result<judge::EventVerdict, ModelError> {
        let reply = self.call(EVENT_PATH, &event_request(item))?;
        let tier = reply.get("tier").and_then(Value::as_u64).unwrap_or(3).min(3) as u8;
        // Read once and carried into every `Ok` arm below: `judge_pipeline.ts` writes a
        // `judgments` row — and so a `judgment_id` — for the rescued-`unsure` replies exactly as
        // it does for an honest verdict (lines 233 and 271), so the id is not conditional on
        // which arm below is taken.
        let judgment_id = judgment_id_of(&reply);
        match self.verdict_of(EVENT_PATH, &reply) {
            Ok(verdict) => Ok(judge::EventVerdict {
                verdict: verdict.get("verdict").and_then(Value::as_str).unwrap_or_default().to_string(),
                why: judge::one_line(verdict.get("why").and_then(Value::as_str).unwrap_or(""), 140),
                confidence: verdict.get("confidence").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 1.0),
                tier,
                judgment_id,
            }),
            // A spent cap answers every remaining item identically and must stay retryable
            // tomorrow — never recorded as if the event itself had been considered.
            Err(ModelError::Capped) => Err(ModelError::Capped),
            // L7: out of credit is global and not a judgment of the event: never rescued as
            // `unsure`, so the uid is asked again once the provider is back.
            Err(ModelError::OutOfCredit) => Err(ModelError::OutOfCredit),
            // Final review item 1: `judge_pipeline.ts` answers a provider outage as HTTP 200 with
            // `cause: "model failed"`. Recording that as `unsure` would bury every event judged
            // during the outage for good, so only a repeatable cause is rescued.
            Err(ModelError::Failed(reason))
                if !reply
                    .get("cause")
                    .and_then(Value::as_str)
                    .is_some_and(|cause| REPEATABLE_CAUSES.contains(&cause)) =>
            {
                Err(ModelError::Failed(reason))
            }
            Err(ModelError::Failed(reason)) => Ok(judge::EventVerdict {
                verdict: "unsure".to_string(),
                why: judge::one_line(&reason, 140),
                confidence: 0.0,
                tier,
                judgment_id,
            }),
        }
    }
}

/// One judged message the service is holding for this device.
#[derive(Debug, Clone, PartialEq)]
pub struct GmailItem {
    pub uid: String,
    pub tier: String,
    pub title: String,
    pub course: Option<String>,
    pub due: Option<String>,
    pub effort_hours: Option<f64>,
    pub importance: Option<i64>,
    pub why: String,
    pub confidence: f64,
    /// F6b: `gmail-read`'s row itself (not `payload`) carries `judgment_id` — the `judgments` row
    /// the service wrote for this message, whenever it wrote one — parsed with F4's
    /// [`judgment_id_of`]. Under the Limited Use ruling (global constraint 14) this id stays in
    /// the vault only: `enrich.rs` stamps it onto the note or card it writes, and the device never
    /// reports it, so it is never cross-account material.
    pub judgment_id: Option<String>,
}

/// The body of `POST /judge-email`. Used by the eval harness's parity check and by §13's
/// forwarding fallback; **not by the Gmail path**, which judges server-side because Gmail message
/// text must never reach the device (D12).
///
/// `timezone` is the vault's own IANA name (`cli::vault_timezone_name`) — an optional key so the
/// due resolver can convert a relative word ("tonight") onto the student's clock instead of the
/// email header's own offset. Omitted entirely, never sent null or empty, when the vault names
/// none (T4 follow-up to `_shared/judge_due.ts`).
pub fn email_request(item: &judge::EmailItem, timezone: Option<&str>) -> Value {
    let mut body = json!({
        "kind": "email",
        "item": {
            "message_id": item.message_id,
            "subject": judge::one_line(&item.subject, 200),
            "from": judge::one_line(&item.from, 200),
            "date": item.date,
            "text": judge::clip(item.text.trim(), judge::MAX_BODY_CHARS),
        },
        "heuristics_seed": { "known_courses": item.known_courses }
    });
    if let Some(tz) = timezone.filter(|t| !t.is_empty()) {
        body["timezone"] = json!(tz);
    }
    body
}

impl judge::EmailModel for CloudModel<'_> {
    fn judge_email(&self, item: &judge::EmailItem) -> Result<judge::EmailVerdict, ModelError> {
        let reply = self.call(EMAIL_PATH, &email_request(item, self.timezone.as_deref()))?;
        let verdict = self.verdict_of(EMAIL_PATH, &reply)?;
        let text = |key: &str| verdict.get(key).and_then(Value::as_str).map(str::to_string);
        Ok(judge::EmailVerdict {
            tier: text("tier").unwrap_or_else(|| "information".to_string()),
            title: judge::one_line(&text("title").unwrap_or_default(), 200),
            course: text("course"),
            due: text("due"),
            effort_hours: verdict.get("effort_hours").and_then(Value::as_f64).map(|e| e.clamp(0.25, 40.0)),
            importance: verdict.get("importance").and_then(Value::as_i64).map(|i| i.clamp(1, 5)),
            why: judge::one_line(&text("why").unwrap_or_default(), 140),
            confidence: verdict.get("confidence").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 1.0),
        })
    }
}

/// Pull what the service has queued, acknowledging what the last pull wrote.
///
/// **A pull, never a push** — the device asks inside its own slot, so a laptop that is off for a
/// week simply asks later and gets everything. `ack` is the previous pull's uids: a row is only
/// marked delivered once the device has actually written it, so a crash between the reply and the
/// write costs a repeat, not a lost task. `more` is the service's own: it stopped at its wall-clock
/// budget and the device should ask again in this same slot. `deferred` is how many messages the
/// service read and could not queue — a spent cap, a low-confidence verdict, a model failure. They
/// are neither queued nor marked seen server-side, so they come back; the count exists so a slot
/// that wrote nothing can say whether there was nothing to write or the service could not answer
/// (C2 final review E-4).
/// The exact `error` text `/gmail-read` answers when P2 (the Google client) was never set on this
/// deployment (`handler.ts`'s `missing: "config"` branch). Matched exactly (R-C2-E45 (3)) so a
/// platform 503 — a redeploy, a gateway hiccup, anything that is not THIS situation — stays a
/// genuine `CloudError::Status` rather than telling a student Google sign-in is unconfigured when
/// the real answer is "try later".
const GMAIL_NOT_CONFIGURED_DETAIL: &str = "Google sign-in is not configured on this deployment";

pub struct GmailPull {
    pub items: Vec<GmailItem>,
    pub more: bool,
    pub deferred: u64,
    /// L7: the service's `went_quiet` flag — a connected Gmail in which it has found no mail for a
    /// week. `None` when the reply carries no such key or a non-boolean one (an older server).
    pub went_quiet: Option<bool>,
}

pub fn pull_gmail_queue(
    client: &CloudClient,
    ack: &[String],
    timezone: Option<&str>,
) -> Result<GmailPull, CloudError> {
    // R-C2-E41: an unconfigured deployment (no P2) is the one situation `/gmail-read` answers
    // with a real HTTP failure rather than `quiet: true` — there may be no account row to name a
    // reason against at all. Caught here, once, so every caller downstream sees the same closed
    // `QuietReason` set regardless of which of the two shapes the service used to say it.
    // T9: `accepts` declares the tiers this engine routes; the service hands `completion` to no
    // device that does not declare it (an older engine would file it as a `kind: task` card).
    // `timezone` is the vault's own IANA name (`cli::vault_timezone_name`), so `judge_due.ts`'s
    // resolver can convert a relative word onto the student's clock rather than the message's own
    // header offset — omitted entirely, never null or empty, when the vault names none.
    let mut body = json!({ "ack": ack, "accepts": ["completion"] });
    if let Some(tz) = timezone.filter(|t| !t.is_empty()) {
        body["timezone"] = json!(tz);
    }
    let reply = match client.post("/gmail-read", &body) {
        Ok(reply) => reply,
        Err(CloudError::Status { code: 503, ref detail }) if detail == GMAIL_NOT_CONFIGURED_DETAIL => {
            return Err(CloudError::Quiet(QuietReason::NotConfigured));
        }
        Err(e) => return Err(e),
    };
    if reply.get("quiet").and_then(Value::as_bool).unwrap_or(false) {
        let reason = match reply.get("reason").and_then(Value::as_str) {
            Some("no_gmail_scope") => QuietReason::NoGmailScope,
            // Every other reason — "revoked" and any the device does not recognise — reads as
            // revoked: the one quiet reason a student can act on ("reconnect from settings").
            _ => QuietReason::Revoked,
        };
        return Err(CloudError::Quiet(reason));
    }
    let more = reply.get("more").and_then(Value::as_bool).unwrap_or(false);
    let deferred = reply.get("deferred").and_then(Value::as_u64).unwrap_or(0);
    let mut out = Vec::new();
    for row in reply.get("items").and_then(Value::as_array).into_iter().flatten() {
        let p = row.get("payload").unwrap_or(&Value::Null);
        let text = |key: &str| p.get(key).and_then(Value::as_str).map(str::to_string);
        let Some(uid) = row.get("uid").and_then(Value::as_str) else { continue };
        out.push(GmailItem {
            uid: uid.to_string(),
            tier: row.get("tier").and_then(Value::as_str).unwrap_or("information").to_string(),
            title: judge::one_line(&text("title").unwrap_or_default(), 200),
            course: text("course"),
            due: text("due"),
            effort_hours: p.get("effort_hours").and_then(Value::as_f64).map(|e| e.clamp(0.25, 40.0)),
            importance: p.get("importance").and_then(Value::as_i64).map(|i| i.clamp(1, 5)),
            why: judge::one_line(&text("why").unwrap_or_default(), 140),
            confidence: p.get("confidence").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 1.0),
            // F6b: the row's own `judgment_id`, not `payload`'s — same door `judge`/`judge_event`
            // already use, so a malformed or absent id reads exactly like an old server's reply.
            judgment_id: judgment_id_of(row),
        });
    }
    let went_quiet = reply.get("went_quiet").and_then(Value::as_bool);
    Ok(GmailPull { items: out, more, deferred, went_quiet })
}

// ---------------------------------------------------------------------------
// Email forwarding's two service calls (spec §6.1)
// ---------------------------------------------------------------------------

/// A mailbox's state as `mail-pull` reports it (`mail_addresses.status`, spec §5.1). It is data: a
/// non-active mailbox is a heads-up and a named line, never an error, which is why a mail pull has no
/// `Quiet` arm. A word this engine does not know reads [`Unknown`](MailboxState::Unknown), never
/// active, and carries no text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailboxState {
    Pending,
    Confirmed,
    Active,
    Quiet,
    Blocked,
    Off,
    PausedSend,
    Lapsed,
    Revoked,
    Unknown,
}

impl MailboxState {
    fn from_word(word: &str) -> MailboxState {
        match word {
            "pending" => MailboxState::Pending,
            "confirmed" => MailboxState::Confirmed,
            "active" => MailboxState::Active,
            "quiet" => MailboxState::Quiet,
            "blocked" => MailboxState::Blocked,
            "off" => MailboxState::Off,
            "paused_send" => MailboxState::PausedSend,
            "lapsed" => MailboxState::Lapsed,
            "revoked" => MailboxState::Revoked,
            _ => MailboxState::Unknown,
        }
    }
}

/// One forwarded mailbox as the pull's answer shows it (§4.10's *Shown*): its state, when Knowlu last
/// turned its forwarding back on, and the service's counters. No address and no token: the pull
/// names a mailbox by `address_id` only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailboxReport {
    pub address_id: String,
    pub state: MailboxState,
    /// `reenabled_at` (§4.11 step 2): set when the saved session turned forwarding back on.
    pub reenabled_at: Option<jiff::Timestamp>,
    pub unbound: u64,
    pub unauthenticated: u64,
    pub expired: u64,
}

/// What `POST /mail-pull` answered. The wire shapes are written in the plan's T4.4 and T4.5 (the
/// authority the cloud lane builds to); the shape, by the `mail_claims` columns of spec §5.1:
/// `{messages: [{uid, message_date, ordering_date, sender_name, sender_addr, phase, authenticity,
/// claims, judgment_id}], mailboxes: [{address_id, status, reenabled_at, unbound, unauthenticated,
/// expired}], more}`.
#[derive(Debug, Clone, PartialEq)]
pub struct MailPull {
    /// In the order the service delivered them, which is (ordering date, uid) with a closed batch
    /// whole and live mail queued during it after it (§4.8 step 1). Never re-sorted here.
    pub messages: Vec<crate::mailreconcile::Message>,
    pub mailboxes: Vec<MailboxReport>,
    /// Message uid to the `judgments` row the service wrote for it (F4's shape check, as for a Gmail
    /// item), for the cards and notes T6.2 writes. [`Message`](crate::mailreconcile::Message) has no
    /// such field, and a message with no valid id has no entry. Under the Limited Use ruling the id
    /// stays in the vault and is never reported.
    pub judgment_ids: std::collections::BTreeMap<String, String>,
    /// The service stopped at its wall-clock budget; ask again in this slot (as `GmailPull::more`).
    pub more: bool,
    /// Rows that were not a message (no mail uid, no readable ordering date, sender or phase). They
    /// are not acked, so they come back; the count lets a slot say the service had more than it wrote.
    pub unreadable: u64,
}

fn mail_uid_shaped(uid: &str) -> bool {
    uid.strip_prefix("mail:").is_some_and(|h| !h.is_empty() && h.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

/// §5.1's claim, re-checked for shape on the device. One that fails the check keeps its place as a
/// noise claim, so `mail:<h>:<n>` (the claim's index) never shifts for the others.
fn claim_of(value: &Value) -> crate::mailreconcile::Claim {
    use crate::mailreconcile::{Claim, ClaimKind, ClaimSource};
    serde_json::from_value::<Claim>(value.clone()).unwrap_or(Claim {
        kind: ClaimKind::Noise,
        course: None,
        target: None,
        field: None,
        value: None,
        item: None,
        topic: None,
        evidence: String::new(),
        why: String::new(),
        confidence: 0.0,
        source: ClaimSource::Model,
        resolution: None,
    })
}

fn timestamp_of(row: &Value, key: &str) -> Option<jiff::Timestamp> {
    row.get(key).and_then(Value::as_str).and_then(|text| text.parse().ok())
}

fn message_of(row: &Value) -> Option<crate::mailreconcile::Message> {
    use crate::mailreconcile::{Authenticity, Message, Phase, Sender};
    let text = |key: &str| row.get(key).and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_string);
    let uid = text("uid").filter(|uid| mail_uid_shaped(uid))?;
    // Only an `aligned` backfill original may write directly (§4.9), so anything else reads unaligned.
    let authenticity = match row.get("authenticity").and_then(Value::as_str) {
        Some("aligned") => Authenticity::Aligned,
        _ => Authenticity::Unaligned,
    };
    let phase = match row.get("phase").and_then(Value::as_str)? {
        "backfill" => Phase::Backfill,
        "live" | "recover" => Phase::Live,
        _ => return None,
    };
    Some(Message {
        uid,
        ordering_date: timestamp_of(row, "ordering_date")?,
        message_date: timestamp_of(row, "message_date"),
        phase,
        authenticity,
        sender: Sender { name: text("sender_name"), address: text("sender_addr")? },
        claims: row.get("claims").and_then(Value::as_array).map(|claims| claims.iter().map(claim_of).collect()).unwrap_or_default(),
    })
}

fn mailbox_of(row: &Value) -> Option<MailboxReport> {
    let count = |key: &str| row.get(key).and_then(Value::as_u64).unwrap_or(0);
    Some(MailboxReport {
        address_id: row.get("address_id").and_then(Value::as_str).filter(|id| !id.is_empty())?.to_string(),
        state: MailboxState::from_word(row.get("status").and_then(Value::as_str).unwrap_or("")),
        reenabled_at: timestamp_of(row, "reenabled_at"),
        unbound: count("unbound"),
        unauthenticated: count("unauthenticated"),
        expired: count("expired"),
    })
}

/// `POST /mail-pull {ack}`: what the service has queued from forwarded mail, acknowledging the uids the
/// last pull wrote (spec §4.8 step 1, §6.1). Like `pull_gmail_queue` it is a pull the device asks for
/// inside its own slot, and an ack is only the uids already written, so a crash costs a repeat.
///
/// **No `Quiet` arm.** A mailbox's state arrives as data in [`MailPull::mailboxes`]; a reply carrying
/// Gmail's `quiet` keys is still a mail pull, and `/gmail-read`'s not-configured 503 stays a
/// `Status`. Every failure is a [`CloudError`] whose `label()` is a closed word, with no mail text,
/// address or session in it.
pub fn pull_mail_claims(client: &CloudClient, ack: &[String]) -> Result<MailPull, CloudError> {
    let reply = client.post("/mail-pull", &json!({ "ack": ack }))?;
    // Unlike `pull_gmail_queue`, a reply with no `messages` array is not an empty pull: the keys are a
    // contract with `functions/mail-pull` (plan T4.4), and drift there must be loud, not mail that
    // silently never lands.
    let rows = reply
        .get("messages")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| CloudError::Body("the reply has no `messages` array".to_string()))?;
    let messages: Vec<_> = rows.iter().filter_map(message_of).collect();
    let judgment_ids = messages
        .iter()
        .zip(rows.iter().filter(|row| message_of(row).is_some()))
        .filter_map(|(message, row)| Some((message.uid.clone(), judgment_id_of(row)?)))
        .collect();
    Ok(MailPull {
        unreadable: (rows.len() - messages.len()) as u64,
        messages,
        judgment_ids,
        mailboxes: reply.get("mailboxes").and_then(Value::as_array).into_iter().flatten().filter_map(mailbox_of).collect(),
        more: reply.get("more").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// One of a course's items offered to `mail-resolve` (D12): the only vault text the call sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub id: String,
    pub title: String,
    pub due: Option<String>,
}

/// One course's ambiguous claims and the course's candidate items (D12, §4.8 step 3). The claims go as
/// references, `(message uid, index)`: the service holds their text, so none travels back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveBatch {
    pub course: String,
    pub claims: Vec<crate::mailreconcile::ClaimRef>,
    pub candidates: Vec<Candidate>,
}

/// The service's answer for one claim, which it also stores on the claim row so a re-pull replays it
/// (D12). `target_id: None` is the answer "none": the claim becomes a notice, never a guess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveAnswer {
    pub claim: crate::mailreconcile::ClaimRef,
    pub target_id: Option<String>,
}

/// `POST /mail-resolve`: one call per course batch. Wire shape: request `{course, claims: [{uid,
/// index}], candidates: [{id, title, due}]}`, reply `{answers: [{uid, index, target_id}]}`.
///
/// The device re-checks the reply. An id that is not one of the batch's candidates reads `None` (the
/// service's own rule, held here too); an answer for a claim the batch never held is dropped; a claim
/// the reply left out has **no entry**, never a `None`, so it is asked again at the next slot instead
/// of being taken as "no match". The answers come back in the order of the batch's claims.
pub fn resolve_mail(client: &CloudClient, batch: &ResolveBatch) -> Result<Vec<ResolveAnswer>, CloudError> {
    let body = json!({
        "course": batch.course,
        "claims": batch.claims.iter().map(|c| json!({ "uid": c.message, "index": c.index })).collect::<Vec<_>>(),
        "candidates": batch.candidates.iter().map(|c| json!({ "id": c.id, "title": c.title, "due": c.due })).collect::<Vec<_>>(),
    });
    let reply = client.post("/mail-resolve", &body)?;
    let answered = |claim: &crate::mailreconcile::ClaimRef| {
        reply.get("answers").and_then(Value::as_array).into_iter().flatten().find(|a| {
            a.get("uid").and_then(Value::as_str) == Some(claim.message.as_str())
                && a.get("index").and_then(Value::as_u64) == Some(claim.index as u64)
        })
    };
    Ok(batch
        .claims
        .iter()
        .filter_map(|claim| {
            let answer = answered(claim)?;
            let target_id = answer
                .get("target_id")
                .and_then(Value::as_str)
                .filter(|id| batch.candidates.iter().any(|c| c.id == *id))
                .map(str::to_string);
            Some(ResolveAnswer { claim: claim.clone(), target_id })
        })
        .collect())
}

/// What one probe found, with the transport case told apart (Gmail connect spec §4.3, Q1 (a′)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// The arm may run: a 2xx, and every answer that is neither fatal nor transport — a 404 from a
    /// deployment without `judge-rules`, a 429, any other 5xx, an unreadable body.
    Clear,
    /// 401, 402, 403 or the auth service's 503 ([`CloudError::fatal`]), which answer every item the
    /// same way. `model.fatal()` is set to this label.
    Fatal(&'static str),
    /// No HTTP answer at all (`CloudError::Transport`, already scrubbed of the bearer). Sets
    /// nothing on `model.fatal()`.
    Transport(CloudError),
}

impl CloudModel<'_> {
    /// Ask once, before the batch, whether this account can be judged at all.
    ///
    /// `Some(reason)` for the answers that will not change item by item — no session, no
    /// entitlement, not allowed, the session could not be checked — and `None` for everything
    /// else, including "no network". The
    /// probe is `GET /judge-rules`, which every account may call, costs no model tokens and
    /// charges no cap. This answer, and its effect on `fatal()`, are unchanged by Q1 (a′):
    /// [`CloudModel::probe_outcome`] is the same call with the transport case reported on its own,
    /// and it is what the cloud arm in `enrich::run_lines_with` asks.
    ///
    /// **Before Task 12 deploys `judge-rules`, this is a 404** — which is not `fatal()`, so it
    /// answers `None` and the batch proceeds exactly as it would have. That is deliberate: the
    /// probe is an optimisation for the two answers that repeat, never a gate.
    pub fn probe(&self) -> Option<&'static str> {
        match self.probe_outcome() {
            ProbeOutcome::Fatal(reason) => Some(reason),
            ProbeOutcome::Clear | ProbeOutcome::Transport(_) => None,
        }
    }

    /// [`CloudModel::probe`], with a transport failure reported as [`ProbeOutcome::Transport`]
    /// rather than folded into "carry on" (Q1 (a′)). A fatal status sets `fatal()` exactly as
    /// `probe()` always has; a transport failure, a 429 or any other 5xx sets nothing.
    pub fn probe_outcome(&self) -> ProbeOutcome {
        match self.client.get("/judge-rules") {
            Ok(_) => ProbeOutcome::Clear,
            Err(e) if e.fatal() => {
                self.fatal.set(Some(e.label()));
                ProbeOutcome::Fatal(e.label())
            }
            Err(e @ CloudError::Transport(_)) => ProbeOutcome::Transport(e),
            Err(_) => ProbeOutcome::Clear,
        }
    }
}

/// One promoted-rule proposal the service is offering.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleProposal {
    pub id: i64,
    pub kind: String,
    pub feature: String,
    pub value: String,
    pub verdict: Value,
    pub proposed_at: String,
}

pub fn pull_rule_proposals(client: &CloudClient) -> Result<Vec<RuleProposal>, CloudError> {
    let reply = client.get("/judge-rules")?;
    let mut out = Vec::new();
    for row in reply.get("proposals").and_then(Value::as_array).into_iter().flatten() {
        let text = |key: &str| row.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let Some(id) = row.get("id").and_then(Value::as_i64) else { continue };
        out.push(RuleProposal {
            id,
            kind: text("kind"),
            feature: text("feature"),
            value: text("value"),
            verdict: row.get("verdict").cloned().unwrap_or(Value::Null),
            proposed_at: text("proposed_at"),
        });
    }
    Ok(out)
}

pub fn decide_rule(client: &CloudClient, id: i64, decision: &str) -> Result<(), CloudError> {
    client.post("/judge-rules", &json!({ "id": id, "decision": decision })).map(|_| ())
}

/// F8: what `/telemetry` said about one batch of label rows. `unowned` (the judgment is not this
/// account's, or not of the kind claimed) and `refused` (a verdict row that labels nothing) are
/// F7's optional counts, present only when the batch held a label row: an absent count reads as 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LabelsSent {
    pub saved: usize,
    pub unowned: usize,
    pub refused: usize,
}

/// F8: POST label rows (`enrich::report_labels` builds them) to `/telemetry`, the endpoint the app
/// already sends class (b) corrections to — `{"events": [], "corrections": rows}`. The service
/// authenticates, deduplicates on `corrections_once` and refuses free text, so a resend after a
/// lost reply lands on the same rows.
pub fn post_labels(client: &CloudClient, rows: &[Value]) -> Result<LabelsSent, CloudError> {
    let reply = client.post("/telemetry", &json!({ "events": [], "corrections": rows }))?;
    let count = |key: &str| reply.get(key).and_then(Value::as_u64).unwrap_or(0) as usize;
    Ok(LabelsSent { saved: count("corrections"), unowned: count("unowned"), refused: count("refused") })
}

/// The account's LMS calendar feed, fetched by the service (cloud design §3.1). **Transport, not
/// judgment** — `ingest` parses what comes back with the same `parse_ics` the golden `today.md`
/// oracle covers, so the vault's bytes are unchanged by the move.
///
/// `first_run` asks `GET /ingest-ics?first_run=1` — set only on the vault's first-ever ingest
/// (`ingest::is_first_run`) — because that is the one run with no seen-ledger to tell the device
/// which uids are already archived. The returned `past_due_uids` is Task 8a's: this function
/// returns an empty `Vec` whenever the reply carries no such field, which is every reply until
/// Task 8a's server change ships.
pub fn fetch_ics(client: &CloudClient, first_run: bool) -> Result<(String, Vec<String>), CloudError> {
    let path = if first_run { "/ingest-ics?first_run=1" } else { "/ingest-ics" };
    let reply = client.get(path)?;
    let ics = reply
        .get("ics")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| CloudError::Body("the reply carried no ics field".to_string()))?;
    let past_due_uids = reply
        .get("past_due_uids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    Ok((ics, past_due_uids))
}

/// One calendar feed, as ICS, from the service (cloud design §11a, §4.1–§4.2). **Transport, not
/// judgment** — `calfeed` parses what comes back with the same `parse_calendar_ics` the golden
/// `today.md` oracle covers, bounds it to the same 28-day horizon and falls back to the same
/// snapshot.
///
/// The request always asks `&accepts=series`; the function only ever fills `series` for
/// `name=google`, so this is one call whether or not the caller wants it. The second element of
/// the pair is the reply's `series` field, verbatim, when the reply carries one — **`None` only
/// when the field is absent**, which is every reply from a server that predates §4.1 ("new engine,
/// old function", §4.3) and every reply for a feed the function never sends series for. Nothing
/// here validates the shape of `series`; that is `commitments::refresh_series`'s job.
///
/// `Err(String)` because the caller is `Fetchers.calendar`, whose contract predates this module
/// and whose failure already degrades to "using snapshot".
pub fn fetch_calendar(client: &CloudClient, name: &str) -> Result<(String, Option<Value>), String> {
    let reply = client
        .get(&format!("/ingest-calendar?name={}&accepts=series", urlencode_component(name)))
        .map_err(|e| e.to_string())?;
    let ics = reply
        .get("ics")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "the reply carried no ics field".to_string())?;
    let series = reply.get("series").cloned();
    Ok((ics, series))
}

/// Fetch one event feed through the service (cloud design §3.1). **Transport, and nothing else**:
/// this is what `rank`'s existing `Fetchers.events` seam is handed, and it is why the HTML sources
/// finally return a page — a server can present a real browser's headers and follow a redirect
/// chain the desktop's agent could not. `rank` still never calls a model (decision 11), and
/// `rank_cannot_reach_a_judgment_endpoint` proves it structurally.
///
/// `Err(String)` rather than `CloudError`, because the caller is `Fetchers.events`, whose contract
/// predates this module and whose failure already degrades to "keep the last known roster".
pub fn fetch_event_source(client: &CloudClient, url: &str) -> Result<String, String> {
    let reply = client.post("/events", &json!({ "url": url })).map_err(|e| e.to_string())?;
    reply
        .get("body")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "the reply carried no body field".to_string())
}

/// The three characters a feed name could carry that a query string would misread. Not a general
/// percent-encoder: a feed name comes from `config/ingest.yaml`, and anything wilder than this
/// should fail loudly at the server rather than be smuggled through.
fn urlencode_component(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            other => other.encode_utf8(&mut [0u8; 4]).bytes().map(|b| format!("%{b:02X}")).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client_at(base: String) -> CloudClient {
        let cfg = CloudConfig {
            api_base: base,
            anon_key: "anon".into(),
            session_credential_target: "knowlu/test/session".into(),
            account_id: "acct-1".into(),
        };
        CloudClient::new(&cfg, "jwt-not-a-secret")
    }

    /// One `127.0.0.1:0` listener that answers a single request with `code` and an empty JSON
    /// body, then closes. No egress, no name resolution.
    fn one_reply(code: u16) -> (String, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let handle = std::thread::spawn(move || {
            use std::io::{BufRead, BufReader, Write};
            let Ok((mut stream, _)) = listener.accept() else { return };
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" {
                    break;
                }
            }
            let reply = format!(
                "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}"
            );
            let _ = stream.write_all(reply.as_bytes());
            let _ = stream.flush();
        });
        (format!("http://127.0.0.1:{port}/functions/v1"), handle)
    }

    /// Q1 (a′) guard: 401, 402 and 403 on the probe still set `model.fatal()` to their label and
    /// answer it from `probe()`; a transport failure does not, and is reported on its own.
    #[test]
    fn a_fatal_probe_still_sets_model_fatal() {
        for (code, label) in [(401, "no session"), (402, "no entitlement"), (403, "not allowed")] {
            let (base, handle) = one_reply(code);
            let client = client_at(base);
            let model = CloudModel::new(&client);
            assert_eq!(model.probe(), Some(label), "HTTP {code}");
            assert_eq!(model.fatal(), Some(label), "HTTP {code}");
            handle.join().expect("the listener thread did not panic");
        }

        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        drop(listener);
        let client = client_at(format!("http://127.0.0.1:{port}/functions/v1"));
        let model = CloudModel::new(&client);
        assert_eq!(model.probe(), None, "a transport failure is not fatal");
        assert_eq!(model.fatal(), None);
        match model.probe_outcome() {
            ProbeOutcome::Transport(e) => {
                assert_eq!(e.label(), "no network");
                assert!(!e.to_string().contains("jwt-not-a-secret"), "{e}");
            }
            other => panic!("expected a transport outcome, got {other:?}"),
        }
        assert_eq!(model.fatal(), None, "reporting transport sets nothing on fatal()");
    }

    /// A loopback listener that answers `replies` in arrival order (200 each) and then stops
    /// listening. Joining it returns the request lines it saw, so a test can count the calls that
    /// actually left the device. Non-blocking and polled against a deadline, so a regression that
    /// sends fewer requests fails the test and never hangs it.
    fn counting_loopback(replies: Vec<String>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        counting_loopback_codes(replies.into_iter().map(|body| (200, body)).collect())
    }

    /// [`counting_loopback`] with each reply's status code scripted too.
    fn counting_loopback_codes(replies: Vec<(u16, String)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let handle = std::thread::spawn(move || {
            use std::io::{BufRead, BufReader, Read, Write};
            let mut seen = Vec::new();
            for (code, body) in replies {
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1500);
                let mut accepted = None;
                while std::time::Instant::now() < deadline {
                    match listener.accept() {
                        Ok(pair) => {
                            accepted = Some(pair);
                            break;
                        }
                        Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
                    }
                }
                let Some((mut stream, _)) = accepted else { break };
                stream.set_nonblocking(false).expect("blocking exchange");
                let mut reader = BufReader::new(stream.try_clone().expect("clone"));
                let (mut first, mut length) = (String::new(), 0usize);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if first.is_empty() {
                        first = line.trim_end().to_string();
                    }
                    if let Some(rest) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = rest.trim().parse().unwrap_or(0);
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
                let mut buf = vec![0u8; length];
                let _ = reader.read_exact(&mut buf);
                seen.push(first);
                let reply = format!(
                    "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(reply.as_bytes());
                let _ = stream.flush();
            }
            seen
        });
        (format!("http://127.0.0.1:{port}/functions/v1"), handle)
    }

    /// L7 plan 3.4, T1 test 6: out of credit is GLOBAL, whatever scopes the daily cap to a path. After
    /// a task call whose reply says `unavailable: "out of credit"`, a `judge_event` call makes no
    /// request, and it returns an `Err` (never an `unsure` verdict), so the uid is asked again next
    /// slot. The loopback holds a second reply (an event verdict) so a regression is answered, not
    /// refused. Red today: two requests reach the loopback, because only a 401, 402 or 403 status stops
    /// every path.
    #[test]
    fn out_of_credit_stops_the_event_pass_and_keeps_the_uid_retryable() {
        use judge::{EventModel, Model};
        let out_of_credit = crate::ledger::dumps_value(&json!({
            "verdict": null, "tier": 3, "outcome": "low confidence",
            "cause": "model failed", "unavailable": "out of credit",
        }));
        let event_verdict = crate::ledger::dumps_value(&json!({
            "verdict": { "verdict": "opportunity", "why": "matches interests", "confidence": 0.9 },
            "tier": 3,
        }));
        let (base, handle) = counting_loopback(vec![out_of_credit, event_verdict]);
        let client = client_at(base);
        let model = CloudModel::new(&client);
        let item = judge::Item {
            id: "task_1111111111".into(), rel_path: "tasks/hw.md".into(), title: "Homework 3".into(),
            body: "Chapters 4 and 5.".into(), source_uid: "blackboard:_1_1".into(),
            created_by: "blackboard".into(), course: None, due: None, effort_hours: 1.0,
            effort_source: "inferred".into(),
        };
        let heuristics = judge::Heuristics {
            course_map: Vec::new(), slice_hours: 1.0, weights: Default::default(), preferences: String::new(),
        };
        assert!(model.judge(&item, &heuristics, &judge::Verdict::default()).is_err(), "the task call fails");
        let event = judge::EventItem { uid: "ics:club:1".into(), title: "Club night".into(), ..Default::default() };
        let answer = model.judge_event(&event);

        let requests = handle.join().expect("the listener thread did not panic");
        assert_eq!(requests.len(), 1, "only the task's request left the device: {requests:?}");
        assert!(requests[0].contains("/judge-task"), "{requests:?}");
        assert!(answer.is_err(), "an Err, never an unsure verdict, so the uid stays pending: {answer:?}");
    }

    // -----------------------------------------------------------------------------------------
    // H-11 follow-up: the auth service's own 503 answers every item alike, so it is run-fatal.
    // -----------------------------------------------------------------------------------------

    /// `_shared/db.ts`'s `AUTH_UNAVAILABLE`, as `fail(503, …)` writes it.
    const AUTH_OUTAGE_BODY: &str = r#"{"error":"the session could not be checked; try again"}"#;

    /// Only the exact sentence on a 503 is fatal. Any other 503 (another body, none, the sentence
    /// on another status, or the sentence nearly) keeps today's reading: retry the next item.
    #[test]
    fn only_the_auth_services_503_is_run_fatal() {
        let outage = CloudError::Status { code: 503, detail: AUTH_UNAVAILABLE_DETAIL.to_string() };
        assert!(outage.fatal());
        assert_eq!(outage.label(), "the session could not be checked");
        for other in [
            CloudError::Status { code: 503, detail: String::new() },
            CloudError::Status { code: 503, detail: "upstream overloaded".to_string() },
            CloudError::Status { code: 503, detail: "the session could not be checked".to_string() },
            CloudError::Status { code: 503, detail: "The session could not be checked; try again".to_string() },
            CloudError::Status { code: 503, detail: GMAIL_NOT_CONFIGURED_DETAIL.to_string() },
            CloudError::Status { code: 500, detail: AUTH_UNAVAILABLE_DETAIL.to_string() },
        ] {
            assert!(!other.fatal(), "{other:?}");
            assert_eq!(other.label(), "the service refused", "{other:?}");
        }
    }

    /// The engine's copy of the sentence is the cloud's, byte for byte: a reworded `AUTH_UNAVAILABLE`
    /// would turn the outage back into one request per item with every other suite still green.
    #[test]
    fn the_auth_outage_sentence_is_the_clouds() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../cloud/supabase/functions/_shared/db.ts");
        let source = std::fs::read_to_string(&path).expect("the shared db source is in the repository");
        let line = source
            .lines()
            .find(|l| l.trim_start().starts_with("export const AUTH_UNAVAILABLE ="))
            .expect("db.ts exports no AUTH_UNAVAILABLE");
        assert_eq!(
            line.trim(),
            format!("export const AUTH_UNAVAILABLE = \"{AUTH_UNAVAILABLE_DETAIL}\";"),
            "the auth outage sentence drifted from db.ts"
        );
    }

    /// The probe meets the outage: one request, `fatal()` names it, and a later task call on the
    /// same model sends nothing. The loopback holds a spare verdict so a regression is answered and
    /// counted, never refused.
    #[test]
    fn an_auth_outage_on_the_probe_sets_fatal_and_sends_nothing_more() {
        use judge::Model;
        let verdict = crate::ledger::dumps_value(&json!({ "verdict": { "course": "cs-100" }, "tier": 3 }));
        let (base, handle) = counting_loopback_codes(vec![(503, AUTH_OUTAGE_BODY.to_string()), (200, verdict)]);
        let client = client_at(base);
        let model = CloudModel::new(&client);
        assert_eq!(model.probe(), Some("the session could not be checked"));
        assert_eq!(model.fatal(), Some("the session could not be checked"));
        let item = judge::Item {
            id: "task_1111111111".into(), rel_path: "tasks/hw.md".into(), title: "Homework 3".into(),
            body: String::new(), source_uid: "blackboard:_1_1".into(), created_by: "blackboard".into(),
            course: None, due: None, effort_hours: 1.0, effort_source: "inferred".into(),
        };
        let heuristics = judge::Heuristics {
            course_map: Vec::new(), slice_hours: 1.0, weights: Default::default(), preferences: String::new(),
        };
        assert!(model.judge(&item, &heuristics, &judge::Verdict::default()).is_err());
        let requests = handle.join().expect("the listener thread did not panic");
        assert_eq!(requests.len(), 1, "the probe and nothing else: {requests:?}");
    }

    /// Partway through a batch: the first task call meets the outage and the second sends nothing.
    #[test]
    fn an_auth_outage_on_an_item_stops_the_rest_of_the_batch() {
        use judge::Model;
        let verdict = crate::ledger::dumps_value(&json!({ "verdict": { "course": "cs-100" }, "tier": 3 }));
        let (base, handle) = counting_loopback_codes(vec![(503, AUTH_OUTAGE_BODY.to_string()), (200, verdict)]);
        let client = client_at(base);
        let model = CloudModel::new(&client);
        let item = judge::Item {
            id: "task_1111111111".into(), rel_path: "tasks/hw.md".into(), title: "Homework 3".into(),
            body: String::new(), source_uid: "blackboard:_1_1".into(), created_by: "blackboard".into(),
            course: None, due: None, effort_hours: 1.0, effort_source: "inferred".into(),
        };
        let heuristics = judge::Heuristics {
            course_map: Vec::new(), slice_hours: 1.0, weights: Default::default(), preferences: String::new(),
        };
        assert!(model.judge(&item, &heuristics, &judge::Verdict::default()).is_err());
        assert!(model.judge(&item, &heuristics, &judge::Verdict::default()).is_err());
        let requests = handle.join().expect("the listener thread did not panic");
        assert_eq!(requests.len(), 1, "only the first item's request left the device: {requests:?}");
        assert_eq!(model.fatal(), Some("the session could not be checked"));
    }

    /// The whole judge arm: the probe meets the outage, the slot sends nothing else, the named line
    /// says the session could not be checked, and the step still exits 0. The loopback holds the
    /// replies a running arm would ask for, so a regression is counted, never refused.
    #[test]
    fn an_auth_outage_on_the_probe_ends_the_judge_arm_after_one_request() {
        let v = std::env::temp_dir().join(format!("qo-cloudmodel-auth-outage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&v);
        std::fs::create_dir_all(v.join("tasks")).expect("a scratch vault");
        let no_scope = crate::ledger::dumps_value(&json!({
            "items": [], "read": 0, "quiet": true, "reason": "no_gmail_scope", "more": false,
        }));
        let (base, handle) = counting_loopback_codes(vec![
            (503, AUTH_OUTAGE_BODY.to_string()),
            (200, no_scope),
            (200, r#"{"messages":[],"mailboxes":[],"more":false}"#.to_string()),
            (200, crate::ledger::dumps_value(&json!({ "proposals": [] }))),
        ]);
        let client = client_at(base);
        let opts = crate::enrich::Options {
            via: "local-runner", run_id: None, log_dir: None, limit: 10, budget: crate::enrich::BATCH_BUDGET,
        };
        let (code, lines) = crate::enrich::run_lines_with(&v, &opts, Some(&client));
        let requests = handle.join().expect("the listener thread did not panic");
        let _ = std::fs::remove_dir_all(&v);
        assert_eq!(code, 0, "judge always exits 0: {lines:?}");
        assert_eq!(requests.len(), 1, "the probe and nothing else: {requests:?}");
        assert!(requests[0].starts_with("GET /functions/v1/judge-rules"), "{requests:?}");
        assert_eq!(
            lines[0], "judge: the service answered the session could not be checked; nothing was sent",
            "{lines:?}"
        );
        assert!(!lines.iter().any(|l| l.contains("jwt-not-a-secret")), "the token never prints: {lines:?}");
    }

    // -----------------------------------------------------------------------------------------
    // L7 (named issues): out of credit is a global stop, and the heard flag.
    // -----------------------------------------------------------------------------------------

    fn dead_client() -> CloudClient {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        drop(listener);
        client_at(format!("http://127.0.0.1:{port}/functions/v1"))
    }

    /// `unavailable` is read before `outcome` and `cause`: a reply carrying both it and `capped` is
    /// out of credit, it sets `fatal` to the label, and no path is remembered as capped.
    #[test]
    fn unavailable_is_read_before_the_cap_and_sets_fatal() {
        let client = dead_client();
        for reply in [
            json!({ "verdict": null, "outcome": "low confidence", "cause": "model failed", "unavailable": "out of credit" }),
            json!({ "verdict": null, "outcome": "capped", "unavailable": "out of credit" }),
        ] {
            let model = CloudModel::new(&client);
            assert_eq!(model.verdict_of(TASK_PATH, &reply), Err(ModelError::OutOfCredit), "{reply}");
            assert_eq!(model.fatal(), Some(judge::OUT_OF_CREDIT_LABEL));
            assert!(model.capped.borrow().is_empty(), "it is not a cap");
            assert!(!model.heard_model());
        }
        // An older server's reply, and a word this build does not know, read as before.
        let model = CloudModel::new(&client);
        let plain = json!({ "verdict": null, "outcome": "low confidence", "cause": "model failed" });
        assert!(matches!(model.verdict_of(TASK_PATH, &plain), Err(ModelError::Failed(_))));
        let other = json!({ "verdict": null, "outcome": "capped", "unavailable": "something else" });
        assert_eq!(model.verdict_of(TASK_PATH, &other), Err(ModelError::Capped));
        assert_eq!(model.fatal(), Some(judge::CAPPED_LABEL));
    }

    /// After out of credit, every call on every path returns `OutOfCredit` and makes no request (the
    /// client points at a closed port: a request would surface as a `Failed` transport error).
    #[test]
    fn the_short_circuit_returns_out_of_credit_without_a_request() {
        let client = dead_client();
        let model = CloudModel::new(&client);
        let reply = json!({ "verdict": null, "unavailable": "out of credit" });
        assert_eq!(model.verdict_of(EMAIL_PATH, &reply), Err(ModelError::OutOfCredit));
        for path in [TASK_PATH, EVENT_PATH, EMAIL_PATH] {
            assert_eq!(model.call(path, &json!({})), Err(ModelError::OutOfCredit), "{path}");
        }
    }

    /// The heard flag: a tier-3 verdict, or a tier-3 cause that is a judgment, sets it. A tier 2
    /// reply, a failure, a cap and out of credit do not.
    #[test]
    fn only_a_tier_three_answer_counts_as_hearing_the_model() {
        let client = dead_client();
        let verdict = json!({ "course": "cs-100" });
        let cases = [
            (json!({ "verdict": verdict, "tier": 3 }), true),
            (json!({ "verdict": verdict, "tier": 2 }), false),
            (json!({ "verdict": null, "tier": 3, "outcome": "low confidence", "cause": "below floor" }), true),
            (json!({ "verdict": null, "tier": 3, "outcome": "low confidence", "cause": "truncated" }), true),
            (json!({ "verdict": null, "tier": 2, "outcome": "low confidence", "cause": "below floor" }), false),
            (json!({ "verdict": null, "tier": 3, "outcome": "low confidence", "cause": "model failed" }), false),
            (json!({ "verdict": null, "tier": 3, "outcome": "capped" }), false),
            (json!({ "verdict": null, "tier": 3, "unavailable": "out of credit" }), false),
        ];
        for (reply, heard) in cases {
            let model = CloudModel::new(&client);
            let _ = model.verdict_of(TASK_PATH, &reply);
            assert_eq!(model.heard_model(), heard, "{reply}");
        }
        assert!(!CloudModel::new(&client).heard_model(), "a run that made no call heard nothing");
    }

    /// `went_quiet` is read as a boolean; absent and non-boolean values are `None`.
    #[test]
    fn went_quiet_is_a_boolean_or_none() {
        for (value, want) in [
            (Some(json!(true)), Some(true)),
            (Some(json!(false)), Some(false)),
            (None, None),
            (Some(json!("yes")), None),
            (Some(json!(1)), None),
            (Some(Value::Null), None),
        ] {
            let mut body = json!({ "items": [], "read": 0, "quiet": false, "more": false });
            if let Some(v) = &value {
                body["went_quiet"] = v.clone();
            }
            let (base, handle) = counting_loopback(vec![crate::ledger::dumps_value(&body)]);
            let pull = pull_gmail_queue(&client_at(base), &[], None).expect("a pull");
            assert_eq!(pull.went_quiet, want, "{value:?}");
            handle.join().expect("the listener thread did not panic");
        }
    }

    // -----------------------------------------------------------------------------------------
    // v0.4.4 T4b: the session is read through the credential store the caller hands in (D7 item 3).
    // -----------------------------------------------------------------------------------------

    /// A credential store for a test: it holds the blobs it is given, answers "not found" (1168, the
    /// ordinary missing login) for any other target, and records every read. Nothing here touches
    /// the real Credential Manager, and resolving a session never writes or deletes a login.
    struct FakeStore {
        held: Vec<(String, String)>,
        reads: std::sync::Mutex<Vec<String>>,
    }

    impl FakeStore {
        fn empty() -> FakeStore {
            FakeStore { held: Vec::new(), reads: std::sync::Mutex::new(Vec::new()) }
        }

        fn holding(target: &str, blob: &str) -> FakeStore {
            FakeStore { held: vec![(target.to_string(), blob.to_string())], ..FakeStore::empty() }
        }

        fn reads(&self) -> Vec<String> {
            self.reads.lock().unwrap().clone()
        }
    }

    impl crate::credstore::CredStore for FakeStore {
        fn read(&self, target: &str) -> Result<crate::credstore::Credential, crate::credstore::CredError> {
            self.reads.lock().unwrap().push(target.to_string());
            match self.held.iter().find(|(held, _)| held == target) {
                Some((_, blob)) => Ok(crate::credstore::Credential {
                    username: "acct-1".to_string(),
                    password: crate::credstore::Secret::new(blob.clone()),
                }),
                None => Err(crate::credstore::CredError::NotFound { target: target.to_string(), code: 1168 }),
            }
        }
        fn write(&self, _target: &str, _user: &str, _secret: &str) -> Result<(), crate::credstore::CredError> {
            panic!("resolving a session never writes a login")
        }
        fn exists(&self, target: &str) -> bool {
            self.held.iter().any(|(held, _)| held == target)
        }
        fn delete(&self, _target: &str) -> Result<(), crate::credstore::CredError> {
            panic!("resolving a session never deletes a login")
        }
    }

    /// A scratch vault whose `config/cloud.yaml` names `target` as its session. The `api_base` is
    /// never called: resolving a client makes no request.
    fn vault_naming_session(tag: &str, target: &str) -> std::path::PathBuf {
        let vault = std::env::temp_dir().join(format!("qo-cloudmodel-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&vault);
        std::fs::create_dir_all(vault.join("config")).expect("a scratch vault");
        std::fs::write(
            vault.join("config").join("cloud.yaml"),
            format!(
                "api_base: http://127.0.0.1:9/functions/v1\nanon_key: anon-not-a-secret\n\
                 session_credential_target: {target}\naccount_id: acct-1\n"
            ),
        )
        .expect("the scratch cloud.yaml");
        vault
    }

    /// D7 item 3 (plan P7): `resolve_with` reads the session at the target the vault names, through
    /// the store it is handed and no other. A store with no session there is "no session" in today's
    /// words, the store's own error inside them; a vault with no account reads nothing at all.
    #[test]
    fn resolve_with_reads_the_session_through_the_store_it_is_given() {
        let target = format!("knowlu/t4b-{}/session", std::process::id());
        let vault = vault_naming_session("t4b-store", &target);
        let store = FakeStore::holding(
            &target,
            r#"{"access_token":"jwt-not-a-secret","refresh_token":"refresh-not-a-secret","expires_at":0,"email":"student@example.invalid"}"#,
        );
        let Ok(client) = resolve_with(&vault, &store) else { panic!("the store's session did not resolve") };
        assert_eq!(client.token, "jwt-not-a-secret");
        assert_eq!(store.reads(), [target.clone()]);

        let empty = FakeStore::empty();
        assert_eq!(
            resolve_with(&vault, &empty).err(),
            Some(Unavailable::NoSession(format!("no credential '{target}' in Credential Manager (error 1168)")))
        );
        assert_eq!(empty.reads(), [target]);

        std::fs::remove_file(vault.join("config").join("cloud.yaml")).expect("the scratch cloud.yaml goes");
        let untouched = FakeStore::empty();
        assert_eq!(resolve_with(&vault, &untouched).err(), Some(Unavailable::NoConfig));
        assert!(untouched.reads().is_empty(), "no account, so nothing to read: {:?}", untouched.reads());
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// D7.4: with no credential store (the answer off Windows) a vault that has an account still has
    /// no way to read its session, and the reason keeps the words the off-Windows stub used before it
    /// went. Run with the stub handed in, so the words are held on every system.
    #[test]
    fn with_no_credential_store_the_session_is_missing_in_the_stubs_words() {
        let vault = vault_naming_session("t4b-nostore", "knowlu/t4b-test/session");
        let why = resolve_with(&vault, &crate::credstore::Unavailable).err().expect("no store, so no client");
        assert_eq!(why, Unavailable::NoSession("credential store unavailable on this platform".to_string()));
        assert_eq!(why.label(), "no session");
        assert_eq!(
            why.to_string(),
            "no session in Credential Manager (credential store unavailable on this platform); sign in again"
        );
        let _ = std::fs::remove_dir_all(&vault);
    }

    /// Off Windows, `resolve` is `resolve_with` over this system's store, which is the stub.
    #[cfg(not(windows))]
    #[test]
    fn off_windows_resolve_finds_no_session_in_the_stubs_words() {
        let vault = vault_naming_session("t4b-offwin", "knowlu/t4b-test/session");
        assert_eq!(
            resolve(&vault).err(),
            Some(Unavailable::NoSession("credential store unavailable on this platform".to_string()))
        );
        let _ = std::fs::remove_dir_all(&vault);
    }
}
