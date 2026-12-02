//! The app's front door to the credential store (plan 4a, Task 3; spec §5; v0.4.4 T4a, spec D7.2).
//! The Windows code that was here moved into the engine's `src/wincred.rs`, behind
//! `knowlu_engine::credstore`, so the app and the engine share one implementation per system.
//! `target_for`, `write`, `exists` and `delete` keep their names, signatures and messages, and this
//! module no longer needs Windows to compile: off Windows the store is the engine's stub.
//!
//! **Rules, unchanged from every earlier document:** a secret is never logged, never in a run
//! record, a backup, a fixture, a test name or a plan. Nothing here ever formats a secret — no
//! `Debug`, no `Display`, no error message that carries one; `secret` is only ever passed through.

use knowlu_engine::credstore;

/// `knowlu/<profile_id>/<source>` (decision 6) — two profiles on one machine never share a login,
/// and Quinn's existing `quinn-ops/zybooks` and `quinn-ops/vhl` are a different namespace entirely.
pub fn target_for(profile_id: &str, source: &str) -> String { format!("knowlu/{profile_id}/{source}") }

/// Creates or replaces the login at `target` in this system's store.
pub fn write(target: &str, user: &str, secret: &str) -> Result<(), String> {
    credstore::system().write(target, user, secret).map_err(|e| e.to_string())
}

/// True when a login with this target exists. Never returns or logs its contents.
pub fn exists(target: &str) -> bool { credstore::system().exists(target) }

/// Removes the login. A target that is not there is an error, not a silent success — a "cleared"
/// login the user can still authenticate with is the worst possible outcome.
pub fn delete(target: &str) -> Result<(), String> {
    credstore::system().delete(target).map_err(|e| e.to_string())
}

/// D3.3's guard, checked before any write or delete of a target a vault's config names (Sign in
/// again, Add on an existing block, Delete my data's config-named deletes). A config can be copied,
/// restored or hand-edited, so it can name any entry in the store: another app's login, or the
/// account's own session.
///
/// > A target the config names is used only when it has exactly three `/`-separated parts; the
/// > first is `knowlu`; the second passes `account::is_profile_id`; the third is the `id` of the
/// > block it was read from; and it is not the vault's `session_credential_target`. Anything else
/// > is refused with a reply that names the reason, and nothing is written or deleted.
///
/// A check, never a derivation: the caller still uses the target the config names. Another
/// profile's id passes (a restored vault's config names the profile it was made under), so no
/// vault the app made is refused: `target_for` over a profile id is the only writer of these.
pub fn is_own_login_target(target: &str, id: &str, session_target: &str) -> Result<(), String> {
    let refuse = |why: String| Err(format!("credential target '{target}' is not a Knowlu {id} login: {why}"));
    let parts: Vec<&str> = target.split('/').collect();
    let [first, middle, last] = parts[..] else {
        return refuse(format!("it has {} parts separated by '/', not three", parts.len()));
    };
    if first != "knowlu" {
        return refuse("it does not start with knowlu/".to_string());
    }
    if !crate::account::is_profile_id(middle) {
        return refuse(format!("'{middle}' is not a profile id"));
    }
    if last != id {
        return refuse(format!("it ends in '{last}', not '{id}'"));
    }
    // Credential Manager compares target names without regard to case, so "not the session target"
    // means not that entry: a target that differs from it only in case is the same login.
    if target.eq_ignore_ascii_case(session_target) {
        return refuse("it is this vault's session target".to_string());
    }
    Ok(())
}
