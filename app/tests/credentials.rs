#![cfg(windows)]
use knowlu::credentials::{delete, exists, target_for, write};

/// Every test here that writes, reads or deletes a real credential holds this lock (CLAUDE.md; plan
/// v0.4.4 P14): Credential Manager is one store shared by every test thread and every test process,
/// so this is the cross-process lock in `support/credman_lock.rs`, the same one `account.rs`,
/// `onboarding.rs` and `scheduler.rs` take.
#[path = "support/credman_lock.rs"]
mod credman_lock;
static CREDMAN_LOCK: credman_lock::CredmanLock = credman_lock::CredmanLock::new();

/// Deletes the credential on drop, including on a panicking assertion — so a failing test never
/// leaves `knowlu/test/<id>` behind in Credential Manager. The delete's own result is ignored:
/// by the time this runs the entry is usually already gone (the happy path deletes it explicitly
/// below), and a missing-target error here must never turn a passing test into a panicking one.
struct Cleanup(String);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = delete(&self.0);
    }
}

/// Round-trips one credential through the app's writer and the ENGINE'S reader — the whole point
/// of the module is that `src/wincred.rs` keeps reading, unchanged, what the app now writes.
///
/// The target and the secret are minted at runtime and the target is deleted at the end: no secret
/// and no fixed target ever appears in this repo (spec §5).
#[test]
fn a_credential_written_by_the_app_is_read_by_the_engine_and_then_deleted() {
    let _credman_guard = CREDMAN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let target = format!("knowlu/test/{}", knowlu_engine::ids::new_id("t"));
    let _cleanup = Cleanup(target.clone());
    let user = "knowlu-test@example.invalid";
    let secret = knowlu_engine::ids::new_id("s");

    assert!(!exists(&target), "the throwaway target must not already exist");
    write(&target, user, &secret).expect("write");
    assert!(exists(&target));

    let got = knowlu_engine::wincred::read_credential(&target).expect("the engine reads it");
    assert_eq!(got.username, user);
    assert_eq!(got.password.expose(), secret, "byte-for-byte — the UTF-16 blob-size trap");

    write(&target, user, "second-value-then-overwritten").expect("rewrite is an update, not a duplicate");
    assert_eq!(knowlu_engine::wincred::read_credential(&target).unwrap().password.expose(), "second-value-then-overwritten");

    delete(&target).expect("delete");
    assert!(!exists(&target));
    assert!(knowlu_engine::wincred::read_credential(&target).is_err(), "gone for the engine too");
    assert!(delete(&target).is_err(), "deleting twice is an error, not a silent success");
}

/// The two failure messages the app's front door prints, byte for byte (spec D7.5: no Windows
/// message changes when the bodies move into the engine, v0.4.4 T4a). Each code is the HRESULT
/// windows-rs reports, `e.code().0`: ERROR_NOT_FOUND (1168, 0x80070490) for a delete of a target
/// that is not there, and 0x800706F7 (1783) for a blob over `CRED_MAX_CREDENTIAL_BLOB_SIZE` (2,560
/// bytes, so 1,281 UTF-16 code units), which `CredWriteW` refuses without writing anything. Both
/// literals were read off today's `app/src/credentials.rs` before its bodies moved.
#[test]
fn the_front_doors_failure_messages_are_todays_byte_for_byte() {
    let _credman_guard = CREDMAN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let target = format!("knowlu/test/{}", knowlu_engine::ids::new_id("t"));
    let _cleanup = Cleanup(target.clone());
    assert!(!exists(&target), "the throwaway target must not already exist");

    assert_eq!(delete(&target), Err(format!("credential delete failed for {target}: -2147023728")));

    let over_the_cap = "x".repeat(1_281);
    assert_eq!(
        write(&target, "knowlu-test@example.invalid", &over_the_cap),
        Err(format!("credential write failed for {target}: -2147023113"))
    );
    assert!(!exists(&target), "a refused write wrote nothing");
}

/// Write, read, exists and delete through the engine's interface (v0.4.4 T4a; spec D7): this
/// system's store is Credential Manager, it is the store the app's front door uses, its misses are
/// `NotFound` with 1168 (the code plan P10 reduces to a missing login), and its failures read as
/// today's messages. The secret is compared without being printed.
#[test]
fn a_credential_round_trips_through_the_store_interface() {
    use knowlu_engine::credstore::{self, CredError};
    let _credman_guard = CREDMAN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let store = credstore::system();
    let target = format!("knowlu/test/{}", knowlu_engine::ids::new_id("t"));
    let _cleanup = Cleanup(target.clone());
    let user = "knowlu-test@example.invalid";
    let secret = knowlu_engine::ids::new_id("s");

    assert!(!store.exists(&target), "the throwaway target must not already exist");
    match store.read(&target) {
        Err(CredError::NotFound { target: named, code }) => {
            assert_eq!(named, target);
            assert_eq!(code, 1168, "a missing login is ERROR_NOT_FOUND");
        }
        Err(other) => panic!("a missing target read as {other:?}, not NotFound"),
        Ok(_) => panic!("a target that does not exist resolved"),
    }

    store.write(&target, user, &secret).expect("write");
    assert!(store.exists(&target));
    assert!(exists(&target), "the front door sees what the interface wrote");
    let got = store.read(&target).expect("read");
    assert_eq!(got.username, user);
    assert!(got.password.expose() == secret, "the secret did not come back byte for byte");

    store.write(&target, user, "second-value-then-overwritten").expect("a rewrite is an update");
    assert!(
        knowlu_engine::wincred::read_credential(&target).unwrap().password.expose() == "second-value-then-overwritten",
        "the engine's reader sees the interface's rewrite"
    );

    store.delete(&target).expect("delete");
    assert!(!store.exists(&target));
    assert!(!exists(&target));
    assert!(matches!(store.read(&target), Err(CredError::NotFound { .. })), "gone for every reader");

    let missing = store.delete(&target).expect_err("deleting twice is an error, not a silent success");
    assert_eq!(missing, CredError::Delete { target: target.clone(), code: -2147023728 });
    assert_eq!(Err(missing.to_string()), delete(&target), "the interface and the front door say the same");

    let over_the_cap = "x".repeat(1_281);
    let refused = store.write(&target, user, &over_the_cap).expect_err("a blob over the cap is refused");
    assert_eq!(refused, CredError::Write { target: target.clone(), code: -2147023113 });
    assert_eq!(Err(refused.to_string()), write(&target, user, &over_the_cap));
    assert!(!store.exists(&target), "a refused write wrote nothing");
}

#[test]
fn targets_are_namespaced_per_profile_so_two_profiles_never_share_a_login() {
    assert_eq!(target_for("profile_0123456789", "zybooks"), "knowlu/profile_0123456789/zybooks");
    assert_ne!(target_for("profile_aaaaaaaaaa", "vhl"), target_for("profile_bbbbbbbbbb", "vhl"));
}
