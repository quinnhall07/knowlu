//! The credential store interface every platform implements (v0.4.4 spec, D7; plan T4a).
//!
//! One trait, [`CredStore`]: read, write, check and delete a login by its target name. [`system`]
//! answers this system's store: Windows Credential Manager on Windows, whose code lives in
//! `wincred.rs`, and [`Unavailable`] anywhere else. A caller that touches a login takes a
//! `&dyn CredStore`, so production hands it [`system`]'s and a test hands it a fake.
//!
//! **A secret never leaves the store's caller.** [`Secret`] has no `Display` and a redacting
//! `Debug`; nothing in [`CredError`] ever holds credential material, only a target name, a code or a
//! fixed reason.
//!
//! # Kept exactly (D7.5)
//!
//! - Every target: the store uses the target it is given and never derives one.
//! - On Windows, every message is today's, byte for byte: the read's two (`wincred.rs`' tests pin
//!   them) and the write's and delete's, which `app/src/credentials.rs` printed before its bodies
//!   moved into `wincred.rs`.
//! - Strict blob decoding, the UTF-16 byte count, `CRED_PERSIST_LOCAL_MACHINE`, and delete of a
//!   missing target as an error.
//!
//! # Off Windows (D7.4)
//!
//! [`Unavailable`] answers read, write and delete with [`CredError::NoStore`], "credential store
//! unavailable on this platform": the text the five off-Windows stubs used before this file, as a
//! kind of its own, never `NotFound`, so the sign-in signal (D5) can tell "no store here" from "no
//! login saved". Its `exists` is false. Nothing panics. It is built on every system, so its answers
//! are tested on Windows too; only off Windows does [`system`] return it.

use std::fmt;

/// A password, wrapped so it cannot be printed by accident.
///
/// There is no `Display`, and `Debug` redacts. The only way to reach the characters is
/// [`Secret::expose`], which greps as a single obvious call site in any future diff.
///
/// This stops *accidental* logging. It does not scrub memory — the value goes on to an HTTP
/// request body regardless, and Python holds it in an ordinary `str` for the same lifetime.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Secret(value)
    }

    /// The plaintext. Call this only where the secret is being *used* (an auth POST body), never
    /// where it is being formatted.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// Redacted by hand. Deriving `Debug` here would put the production zyBooks and VHL passwords
/// into any `dbg!`, `unwrap()` panic message or `{:?}` log line that touched a [`Credential`].
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

/// Python's `(username, password)` tuple.
pub struct Credential {
    /// Python: `cred.UserName or ""` — a null `UserName` becomes the empty string, never an error.
    pub username: String,
    pub password: Secret,
}

/// Manual, for the same reason as [`Secret`]'s. The username is shown: it is an account email,
/// which the plan's own verification step printed, and hiding it would make a failed login
/// undiagnosable.
impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credential")
            .field("username", &self.username)
            .field("password", &self.password)
            .finish()
    }
}

/// The one error every store answers with, on every system. Public, so a test's fake store can
/// answer any kind.
///
/// Nothing in here ever holds credential material — that invariant is what makes `Debug` safe to
/// derive on this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredError {
    /// Python: `LookupError(f"no credential {target!r} in Credential Manager (error {code})")`.
    /// `code` is `GetLastError()` — 1168 (`ERROR_NOT_FOUND`) for the ordinary missing-credential
    /// case, which is what the caller sees when the credential has not been written yet.
    NotFound { target: String, code: u32 },
    /// The blob was not valid UTF-16LE. Carries a fixed reason string, never any blob bytes.
    Blob(&'static str),
    /// `CredWriteW` refused. `code` is the HRESULT windows-rs reports (`e.code().0`), which is the
    /// number the app's writer printed before it moved here.
    Write { target: String, code: i32 },
    /// `CredDeleteW` refused, a target that is not there included. `code` as for [`CredError::Write`].
    Delete { target: String, code: i32 },
    /// This system has no credential store Knowlu can use (D7.4). Never a missing login.
    NoStore,
}

impl fmt::Display for CredError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // `{target!r}` in Python: single quotes around the target name.
            CredError::NotFound { target, code } => {
                write!(f, "no credential '{target}' in Credential Manager (error {code})")
            }
            CredError::Blob(why) => write!(f, "credential blob is not valid UTF-16LE ({why})"),
            CredError::Write { target, code } => write!(f, "credential write failed for {target}: {code}"),
            CredError::Delete { target, code } => write!(f, "credential delete failed for {target}: {code}"),
            CredError::NoStore => f.write_str("credential store unavailable on this platform"),
        }
    }
}

/// A credential store: read, write, check and delete one login by its target name.
///
/// `Send + Sync` so one `&dyn CredStore` can serve the app's commands and the scheduler's threads.
pub trait CredStore: Send + Sync {
    /// The username and password saved at `target`.
    fn read(&self, target: &str) -> Result<Credential, CredError>;
    /// Creates or replaces the login at `target`. `secret` is only ever stored, never formatted.
    fn write(&self, target: &str, user: &str, secret: &str) -> Result<(), CredError>;
    /// True when a login is saved at `target`. Never reads or returns its contents.
    fn exists(&self, target: &str) -> bool;
    /// Removes the login at `target`. A target that is not there is an error, not a silent success.
    fn delete(&self, target: &str) -> Result<(), CredError>;
}

/// This system's store: Credential Manager on Windows, [`Unavailable`] anywhere else.
pub fn system() -> &'static dyn CredStore {
    #[cfg(windows)]
    {
        &CredentialManager
    }
    #[cfg(not(windows))]
    {
        &Unavailable
    }
}

/// Windows Credential Manager, through `wincred.rs`. Generic credentials only.
#[cfg(windows)]
pub struct CredentialManager;

#[cfg(windows)]
impl CredStore for CredentialManager {
    fn read(&self, target: &str) -> Result<Credential, CredError> {
        crate::wincred::read_credential(target)
    }
    fn write(&self, target: &str, user: &str, secret: &str) -> Result<(), CredError> {
        crate::wincred::write_credential(target, user, secret)
    }
    fn exists(&self, target: &str) -> bool {
        crate::wincred::credential_exists(target)
    }
    fn delete(&self, target: &str) -> Result<(), CredError> {
        crate::wincred::delete_credential(target)
    }
}

/// No credential store: the answer off Windows (D7.4).
pub struct Unavailable;

impl CredStore for Unavailable {
    fn read(&self, _target: &str) -> Result<Credential, CredError> {
        Err(CredError::NoStore)
    }
    fn write(&self, _target: &str, _user: &str, _secret: &str) -> Result<(), CredError> {
        Err(CredError::NoStore)
    }
    fn exists(&self, _target: &str) -> bool {
        false
    }
    fn delete(&self, _target: &str) -> Result<(), CredError> {
        Err(CredError::NoStore)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_STORE: &str = "credential store unavailable on this platform";

    /// D7.4: the stub's read, write and delete fail as a kind of their own, never `NotFound`, so the
    /// sign-in signal (D5) can tell "no store here" from "no login saved". Its `exists` is false and
    /// nothing panics. The stub is built on every system, so this runs on Windows too.
    #[test]
    fn the_stub_answers_no_store_never_not_found() {
        let stub: &dyn CredStore = &Unavailable;
        let target = "knowlu/profile_0123456789/zybooks";
        match stub.read(target) {
            Err(e) => {
                assert_eq!(e, CredError::NoStore);
                assert_eq!(e.to_string(), NO_STORE);
            }
            Ok(_) => panic!("the stub read a credential"),
        }
        assert_eq!(stub.write(target, "user@example.invalid", "not-a-secret"), Err(CredError::NoStore));
        assert_eq!(stub.delete(target), Err(CredError::NoStore));
        assert!(!stub.exists(target));
        assert!(!stub.exists(""));
        assert_eq!(stub.read("").err(), Some(CredError::NoStore));
    }

    /// Off Windows, this system's store is the stub.
    #[cfg(not(windows))]
    #[test]
    fn off_windows_this_systems_store_is_the_stub() {
        let store = system();
        let target = "knowlu/profile_0123456789/vhl";
        assert_eq!(store.read(target).err(), Some(CredError::NoStore));
        assert_eq!(store.write(target, "user@example.invalid", "not-a-secret"), Err(CredError::NoStore));
        assert_eq!(store.delete(target), Err(CredError::NoStore));
        assert!(!store.exists(target));
    }

    /// D7.5: on Windows every message is today's, byte for byte. The read's two are pinned in
    /// `wincred.rs`' own tests; these are the write's and the delete's, as `app/src/credentials.rs`
    /// formatted them before the move (`credential write failed for {target}: {e.code().0}`).
    #[test]
    fn the_write_and_delete_messages_are_the_apps_byte_for_byte() {
        let target = "knowlu/profile_0123456789/zybooks".to_string();
        assert_eq!(
            CredError::Write { target: target.clone(), code: -2147023113 }.to_string(),
            "credential write failed for knowlu/profile_0123456789/zybooks: -2147023113"
        );
        assert_eq!(
            CredError::Delete { target, code: -2147023728 }.to_string(),
            "credential delete failed for knowlu/profile_0123456789/zybooks: -2147023728"
        );
    }

    /// The store is shared across threads (the app's commands, the scheduler), so a `&dyn CredStore`
    /// must cross one.
    #[test]
    fn a_store_reference_can_cross_threads() {
        fn send_sync<T: Send + Sync + ?Sized>(_: &T) {}
        send_sync(system());
        send_sync(&Unavailable as &dyn CredStore);
    }
}
